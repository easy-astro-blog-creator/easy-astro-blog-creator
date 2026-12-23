//! easy-abc-content - Social links
//! ===============================
//!
//! Where the owner can be found on other sites.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SocialLink {
    pub platform: SocialPlatform,
    pub url: String,
}

impl SocialLink {
    /// `account` is a username, with or without `@`, or already the address of a profile.
    #[must_use]
    pub fn new(platform: SocialPlatform, account: &str) -> Self {
        let name = account.trim_start_matches('@');
        let url = match platform {
            _ if account.contains("://") => account.to_owned(),
            SocialPlatform::LinkedIn => format!("https://www.linkedin.com/in/{name}/"),
            SocialPlatform::Twitter => format!("https://twitter.com/{name}"),
            SocialPlatform::GitHub => format!("https://github.com/{name}"),
            // The ID of a channel, not its name.
            SocialPlatform::YouTube if name.starts_with("UC") && name.len() == 24 => {
                format!("https://www.youtube.com/channel/{name}")
            }
            SocialPlatform::YouTube => format!("https://www.youtube.com/@{name}"),
            SocialPlatform::Facebook => format!("https://www.facebook.com/{name}"),
            SocialPlatform::Instagram => format!("https://www.instagram.com/{name}"),
            SocialPlatform::Snapchat => format!("https://www.snapchat.com/add/{name}"),
            SocialPlatform::Mastodon => {
                let (name, server) = name.split_once('@').unwrap_or((name, "mastodon.social"));
                format!("https://{server}/@{name}")
            }
            SocialPlatform::Discord => format!("https://discord.com/users/{name}"),
            SocialPlatform::Twitch => format!("https://www.twitch.tv/{name}"),
            SocialPlatform::Telegram => format!("https://t.me/{name}"),
            SocialPlatform::WhatsApp => {
                let number = name.replace(|letter: char| !letter.is_ascii_digit(), "");
                format!("https://wa.me/{number}")
            }
            SocialPlatform::Linktree => format!("https://linktr.ee/{name}"),
            SocialPlatform::DiscordServer => format!("https://discord.gg/{name}"),
        };
        Self { platform, url }
    }
}

/// The networks in the order of their icons, spelled like they write their own names. Readers see
/// these names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SocialPlatform {
    LinkedIn,
    Twitter,
    /// Comes from the setting `github_username`.
    #[serde(skip)]
    GitHub,
    YouTube,
    Facebook,
    Instagram,
    Snapchat,
    Mastodon,
    Discord,
    Twitch,
    Telegram,
    WhatsApp,
    Linktree,
    #[serde(rename = "discord_server_invite")]
    DiscordServer,
}
