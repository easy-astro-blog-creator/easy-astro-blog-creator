//! easy-abc-content - Images
//! =========================
//!
//! Finds the pictures of posts, measures them and makes them smaller.

use super::*;

#[derive(Debug, thiserror::Error)]
pub enum ImageErr {
    #[error("the address of an image has spaces, write it like `![A cat](<{0}>)`")]
    Spaces(String),
    #[error("there is no image `{address}` in the folder `{folder}`")]
    Missing { address: String, folder: String },
    #[error("the image `{address}` is called `{name}`, upper and lower case have to be the same")]
    OtherCase { address: String, name: String },
    #[error("`{0}` is not a supported image, save it as JPEG, PNG, WebP, GIF, AVIF or SVG")]
    Unsupported(String),
    #[error("the image `{name}` cannot be read ({reason}), save it again")]
    Unreadable { name: String, reason: String },
}

/// An image that belongs to a post and is published under `/assets/img/`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageAsset {
    pub source: PathBuf,
    /// `/assets/img/hero-1a2b3c4d5e6f7081.webp`. It changes whenever the picture does.
    pub url: String,
    /// `None` for SVG and AVIF.
    pub size: Option<ImageSize>,
    /// Photos and screenshots become small WebP files, all others are published as they are.
    is_converted: bool,
}

impl ImageAsset {
    const WEBP_QUALITY: f32 = 80.0;

    /// The file that an author means by `address`, seen from `folder`.
    pub fn file(folder: &Path, address: &str) -> Result<PathBuf, ImageErr> {
        // Only Windows understands backslashes.
        let file = folder.join(address.replace('\\', "/"));
        if !file.is_file() {
            return Err(ImageErr::Missing {
                address: address.to_owned(),
                folder: Self::name(folder),
            });
        }
        // Windows and macOS find the file anyway, but not the computer that publishes the blog.
        let real = fs::canonicalize(&file).unwrap_or_else(|_| file.clone());
        let (written, name) = (Self::name(&file), Self::name(&real));
        if written != name && written.eq_ignore_ascii_case(&name) {
            let address = address.to_owned();
            return Err(ImageErr::OtherCase { address, name });
        }
        Ok(file)
    }

    pub fn find(folder: &Path, address: &str) -> Result<Self, ImageErr> {
        let source = Self::file(folder, address)?;
        let bytes = Self::read(&source)?;
        let is_svg = source
            .extension()
            .is_some_and(|extension| extension == "svg");
        let (extension, is_converted) = match ::image::guess_format(&bytes) {
            Ok(ImageFormat::Jpeg | ImageFormat::Png | ImageFormat::Bmp) => ("webp", true),
            Ok(ImageFormat::WebP) => {
                let picture = WebPDecoder::new(Cursor::new(&bytes));
                let is_animated = picture.is_ok_and(|picture| picture.has_animation());
                ("webp", !is_animated)
            }
            Ok(ImageFormat::Gif) => ("gif", false),
            Ok(ImageFormat::Avif) => ("avif", false),
            _ if is_svg => ("svg", false),
            _ => return Err(ImageErr::Unsupported(Self::name(&source))),
        };
        let size = if ["svg", "avif"].contains(&extension) {
            None
        } else {
            let (decoder, orientation) =
                Self::decoder(&bytes).map_err(|err| Self::unreadable(&source, &err))?;
            let (width, height) = decoder.dimensions();
            let is_turned = orientation.to_exif() >= 5;
            let (width, height) = if is_turned {
                (height, width)
            } else {
                (width, height)
            };
            NonZeroU32::new(width)
                .zip(NonZeroU32::new(height))
                .map(|(width, height)| ImageSize { width, height })
        };
        let name = HeadingSlugger::slug(&source.file_stem().unwrap_or_default().to_string_lossy());
        let hash = Sha256::digest(&bytes);
        let hash = hash
            .first_chunk()
            .map_or(0, |start| u64::from_be_bytes(*start));
        Ok(Self {
            url: format!("/assets/img/{name}-{hash:016x}.{extension}"),
            source,
            size,
            is_converted,
        })
    }

    /// The content of the file at `url`.
    pub fn published(&self) -> Result<Vec<u8>, ImageErr> {
        let bytes = Self::read(&self.source)?;
        if !self.is_converted {
            return Ok(bytes);
        }
        let unreadable = |err: ImageError| Self::unreadable(&self.source, &err);
        let (mut decoder, orientation) = Self::decoder(&bytes).map_err(unreadable)?;
        let profile = decoder.icc_profile().map_err(unreadable)?;
        let mut picture = DynamicImage::from_decoder(decoder).map_err(unreadable)?;
        picture.apply_orientation(orientation);
        let pixels = Self::in_srgb(picture.into_rgba8(), profile);
        webp::Encoder::from_rgba(&pixels, pixels.width(), pixels.height())
            .encode_simple(false, Self::WEBP_QUALITY)
            .map(|webp| webp.to_vec())
            .map_err(|err| Self::unreadable(&self.source, &format!("{err:?}")))
    }

    fn read(path: &Path) -> Result<Vec<u8>, ImageErr> {
        fs::read(path).map_err(|err| Self::unreadable(path, &err))
    }

    /// Cameras do not turn a photo, they only note how it has to be turned.
    fn decoder(bytes: &[u8]) -> Result<(impl ImageDecoder, Orientation), ImageError> {
        let reader = ImageReader::new(Cursor::new(bytes)).with_guessed_format()?;
        let mut decoder = reader.into_decoder()?;
        let orientation = decoder.orientation()?;
        Ok((decoder, orientation))
    }

    /// Applies the color profile, because the published file does not have one.
    fn in_srgb(pixels: RgbaImage, profile: Option<Vec<u8>>) -> RgbaImage {
        let profile = profile.and_then(|icc| ColorProfile::new_from_slice(&icc).ok());
        let transform = profile.and_then(|profile| {
            let (srgb, options) = (ColorProfile::new_srgb(), TransformOptions::default());
            let transform =
                profile.create_transform_8bit(Layout::Rgba, &srgb, Layout::Rgba, options);
            transform.ok()
        });
        let mut converted = pixels.clone();
        match transform.map(|transform| transform.transform(&pixels, &mut converted)) {
            Some(Ok(())) => converted,
            _ => pixels,
        }
    }

    fn unreadable(path: &Path, reason: &impl ToString) -> ImageErr {
        ImageErr::Unreadable {
            name: Self::name(path),
            reason: reason.to_string(),
        }
    }

    fn name(path: &Path) -> String {
        let name = path.file_name().unwrap_or_default();
        name.to_string_lossy().into_owned()
    }
}

/// In pixels, the way the picture is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImageSize {
    pub width: NonZeroU32,
    pub height: NonZeroU32,
}
