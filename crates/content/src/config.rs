//! easy-abc-content - Site configuration
//! =====================================
//!
//! The settings of a blog, checked and completed.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SiteConfig {
    pub first_name: String,
    pub full_name: String,
    /// `Shelby's Blog`
    pub site_title: String,
    pub site_description: String,
    /// `https://shelbyjenkins.github.io`, without a trailing slash.
    pub site_url: String,
    /// `/personal-blog/images/headshot.png`
    pub headshot_url: String,
    pub headshot_alt: String,
    pub about_me: String,
    pub default_social_image_url: String,
    pub favicon_url: String,
    pub favicon_type: String,
    pub social_links: Vec<SocialLink>,
    /// Whether the pages that explain and demo the blog creator are part of the site.
    pub easy_abc_enabled: bool,
    pub theme: Theme,
}

impl SiteConfig {
    pub fn load(root: &SiteRoot) -> Result<Self, Problem> {
        let problem = |message: String| Problem::new(SiteRoot::CONFIG_FILE, message);
        let source = root.read_text(&root.config_file())?;
        let settings: Settings = toml::from_str(&source).map_err(|err| problem(err.to_string()))?;

        let github = settings.github_username;
        let is_unknown = |letter: char| !letter.is_ascii_alphanumeric() && letter != '-';
        if github.is_empty() || github.contains(is_unknown) {
            return Err(problem(format!("`{github}` is not a GitHub username")));
        }
        let text = |setting: Option<String>, default: String| {
            let setting = setting.map(|text| text.trim().to_owned());
            setting.filter(|text| !text.is_empty()).unwrap_or(default)
        };
        let image = |setting: Option<String>, default: &str| {
            let path = text(setting, default.to_owned());
            let path = path.trim_start_matches('/');
            match ImageAsset::file(&root.public_dir(), path) {
                Ok(_) => Ok(format!("/{path}")),
                Err(err) => Err(problem(err.to_string())),
            }
        };
        let mut accounts = settings.social_media;
        accounts.insert(SocialPlatform::GitHub, github.clone());
        accounts.retain(|_, account| !account.is_empty());

        let first_name = Self::capitalize(&settings.first_name);
        let full_name = Self::capitalize(&settings.full_name);
        Ok(Self {
            site_title: text(settings.site_title, format!("{first_name}'s Blog")),
            site_description: text(
                settings.site_description,
                format!("The personal blog of {full_name}."),
            ),
            site_url: format!("https://{}.github.io", github.to_lowercase()),
            headshot_url: image(settings.headshot_path, "easy-abc/headshot.png")?,
            headshot_alt: text(settings.headshot_alt, format!("A photo of {full_name}")),
            about_me: text(settings.about_me, String::new()),
            default_social_image_url: image(
                settings.default_social_image_path,
                "easy-abc/easyHero.png",
            )?,
            favicon_url: image(settings.favicon_path, "easy-abc/favicon.png")?,
            favicon_type: text(settings.favicon_type, "image/png".to_owned()),
            social_links: accounts
                .iter()
                .map(|(platform, account)| SocialLink::new(*platform, account))
                .collect(),
            easy_abc_enabled: settings.easy_abc_enabled,
            theme: Theme {
                primary: settings.primary_color,
                variant: settings.theme_variant,
            },
            first_name,
            full_name,
        })
    }

    /// `@name`, for the previews on Twitter.
    #[must_use]
    pub fn twitter_handle(&self) -> Option<String> {
        let mut links = self.social_links.iter();
        let link = links.find(|link| link.platform == SocialPlatform::Twitter)?;
        let name = link.url.trim_end_matches('/').rsplit('/').next()?;
        Some(format!("@{name}"))
    }

    /// Turns a path such as `/blog/` into a full address.
    #[must_use]
    pub fn absolute_url(&self, path: &str) -> String {
        let mut url = self.site_url.clone();
        for byte in path.bytes() {
            if byte.is_ascii_alphanumeric() || b"/-._~%!$&'()*+,;=:@".contains(&byte) {
                url.push(char::from(byte));
            } else {
                let _ = write!(url, "%{byte:02X}");
            }
        }
        url
    }

    /// Names typed without any capital letter get them. Others, such as `McDonald`, are kept.
    fn capitalize(name: &str) -> String {
        if name.contains(char::is_uppercase) {
            return name.to_owned();
        }
        name.split(' ')
            .map(|word| {
                let mut letters = word.chars();
                let first = letters.next().into_iter().flat_map(char::to_uppercase);
                first.chain(letters).collect()
            })
            .collect::<Vec<String>>()
            .join(" ")
    }
}

/// `public/easyAbcUserConfig.toml` as the author writes it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Settings {
    full_name: String,
    first_name: String,
    github_username: String,
    #[serde(deserialize_with = "Settings::parse")]
    primary_color: Color,
    #[serde(deserialize_with = "Settings::parse")]
    theme_variant: SchemeVariant,
    headshot_path: Option<String>,
    headshot_alt: Option<String>,
    about_me: Option<String>,
    default_social_image_path: Option<String>,
    favicon_path: Option<String>,
    favicon_type: Option<String>,
    #[serde(default)]
    easy_abc_enabled: bool,
    site_title: Option<String>,
    site_description: Option<String>,
    #[serde(default)]
    social_media: BTreeMap<SocialPlatform, String>,
}

impl Settings {
    fn parse<'de, D: Deserializer<'de>, T: FromStr<Err: fmt::Display>>(
        value: D,
    ) -> Result<T, D::Error> {
        let text = String::deserialize(value)?;
        text.parse().map_err(de::Error::custom)
    }
}
