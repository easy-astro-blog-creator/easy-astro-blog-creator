//! easy-abc - Problems
//! ===================
//!
//! Tells the author what to fix. The page brings its own styles, because it also has to work when
//! nothing else does.

use super::*;

#[component]
pub fn ProblemPage(problems: Problems) -> Element {
    rsx! {
        head {
            meta { charset: "utf-8" }
            meta { name: "viewport", content: "width=device-width, initial-scale=1" }
            title { "Something needs your attention" }
            style {
                "body {{ font: 1.1rem/1.6 system-ui, sans-serif; max-width: 50rem; margin: 4rem auto; padding: 0 1rem; }}"
                "code {{ font-weight: bold; }} pre {{ white-space: pre-wrap; margin: 0.25rem 0 2rem; }}"
            }
        }
        body {
            h1 { "Something needs your attention" }
            p { "Save the corrected file and this page shows your blog again." }
            for (index , problem) in problems.iter().enumerate() {
                section { key: "{index}",
                    code { "{problem.file}" }
                    pre { "{problem.message}" }
                }
            }
        }
    }
}
