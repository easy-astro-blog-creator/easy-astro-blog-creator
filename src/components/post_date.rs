//! easy-abc - Dates
//! ================
//!
//! Dates such as "Mar 24, 2024".

use super::*;

#[component]
pub fn PostDay(date: PostDate) -> Element {
    rsx! {
        time { datetime: date.iso_8601(), {date.long()} }
    }
}
