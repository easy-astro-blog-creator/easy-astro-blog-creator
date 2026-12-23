//! easy-abc - Theme lab
//! ====================
//!
//! Shows the colors of a theme and lets readers try others on the whole page. Both programs contain it.

use colorfun::{
    Color, DistinctColors, Oklch, PaletteName, PaletteStep, SchemeVariant, SemanticRole, Theme,
};
use dioxus::prelude::*;

/// The number from 0 to 1 decides which random colors readers get. Without one, all controls are switched off.
#[component]
pub fn ThemeLab(initial: Theme, random: Option<f64>) -> Element {
    let mut theme = use_signal(|| initial);
    let mut primary_text = use_signal(|| initial.primary.to_string());
    let mut hue = use_signal(|| initial.primary.to_oklch().hue.unwrap_or_default());
    let mut random_colors = use_signal(|| None);

    let mut show = move |primary: Color| {
        theme.write().primary = primary;
        hue.set(primary.to_oklch().hue.unwrap_or_default());
    };
    let mut type_color = move |text: String| {
        if let Ok(primary) = text.parse() {
            show(primary);
        }
        primary_text.set(text);
    };
    let mut slide_hue = move |value: f64| {
        // Colors picked with the slider only differ in their hue.
        let primary = Color::from_oklch(Oklch {
            lightness: 0.4512,
            chroma: 0.267,
            hue: Some(value),
        });
        show(primary);
        primary_text.set(primary.to_string());
        hue.set(value);
    };
    let mut pick_random = move || {
        let color = random_colors
            .write()
            .get_or_insert_with(|| DistinctColors::new(random.unwrap_or_default()))
            .next();
        if let Some(primary) = color {
            show(primary);
            primary_text.set(primary.to_string());
        }
    };
    let pick_variant = move |variant| theme.write().variant = variant;

    rsx! {
        if theme() != initial {
            style { {theme().to_css()} }
        }
        fieldset {
            class: "flex w-full flex-col justify-around text-xs font-medium",
            disabled: random.is_none(),
            div { class: "flex w-full items-end justify-center md:items-center",
                label {
                    class: "tooltip flex w-4/12 flex-col items-center gap-1 text-left md:gap-0",
                    "data-tip": "The color used to generate the theme.",
                    span { class: "w-full text-center", "Primary Color ", sup { class: "sm:hidden", "🛈" } }
                    input {
                        class: "h-9 w-24 shrink appearance-none rounded-sm bg-semantic-surface-variant px-2 text-center text-sm font-semibold text-semantic-on-surface-variant",
                        r#type: "text",
                        spellcheck: "false",
                        value: primary_text,
                        oninput: move |event| type_color(event.value()),
                    }
                }
                div { class: "dropdown flex w-4/12 flex-col items-center gap-1 md:hidden",
                    span { class: "w-full text-center", "Scheme" }
                    div {
                        class: "flex h-9 w-24 cursor-pointer items-center justify-center rounded-sm bg-semantic-surface-variant text-center text-sm font-semibold text-semantic-on-surface-variant",
                        role: "button",
                        tabindex: "0",
                        "aria-label": "Scheme",
                        "Select"
                    }
                    div {
                        class: "dropdown-content top-full z-[1] flex w-max flex-col rounded-lg bg-semantic-surface-variant text-sm",
                        role: "radiogroup",
                        "aria-label": "Scheme",
                        tabindex: "0",
                        VariantChoice {
                            group: "scheme-narrow",
                            label_class: "border-x-2 border-b-2 border-semantic-on-surface-variant first:rounded-t-lg first:border-t-2 last:rounded-b-lg",
                            radio_class: "border-semantic-on-primary-container",
                            chosen: theme().variant,
                            onchoose: pick_variant,
                        }
                    }
                }
                div {
                    class: "tooltip hidden w-max text-center md:block",
                    "data-tip": "Variants generate colors from the primary input in different ways.",
                    span { class: "w-full text-center", "Select Scheme ", sup { "🛈" } }
                    div {
                        class: "flex flex-wrap justify-center gap-x-2",
                        role: "radiogroup",
                        "aria-label": "Scheme",
                        VariantChoice {
                            group: "scheme-wide",
                            label_class: "rounded-lg border border-gray-200",
                            radio_class: "border-semantic-primary-container",
                            chosen: theme().variant,
                            onchoose: pick_variant,
                        }
                    }
                }
            }
            div { class: "mt-4 flex w-full items-center gap-2",
                input {
                    class: "hue-slider h-8 min-w-0 grow rounded-full",
                    r#type: "range",
                    "aria-label": "Hue",
                    min: "0",
                    max: "360",
                    step: "0.1",
                    value: "{hue}",
                    oninput: move |event| {
                        if let Ok(value) = event.parsed() {
                            slide_hue(value);
                        }
                    },
                }
                button {
                    class: "h-8 rounded-full bg-semantic-surface-variant px-4 text-sm font-semibold text-semantic-on-surface-variant",
                    r#type: "button",
                    onclick: move |_| pick_random(),
                    "Random"
                }
            }
        }
        PaletteColors {}
        SemanticColors {}
    }
}

impl ThemeLabProps {
    /// The element that the browser program takes over. It carries the site's theme as `data-` attributes.
    pub const CONTAINER_ID: &str = "theme-lab";
}

/// The radio buttons for the scheme variant. They exist twice, for narrow and for wide screens.
#[component]
fn VariantChoice(
    group: &'static str,
    label_class: &'static str,
    radio_class: &'static str,
    chosen: SchemeVariant,
    onchoose: EventHandler<SchemeVariant>,
) -> Element {
    rsx! {
        for variant in SchemeVariant::ALL {
            label {
                key: "{variant.name()}",
                class: "flex cursor-pointer flex-col items-start justify-between px-2 pb-1 select-none {label_class}",
                span { class: "pb-1", {variant.name()} }
                input {
                    class: "h-3 w-3 appearance-none rounded-full border-2 checked:border-[5px] checked:border-semantic-primary {radio_class}",
                    r#type: "radio",
                    name: group,
                    value: variant.name(),
                    checked: variant == chosen,
                    onchange: move |_| onchoose.call(variant),
                }
            }
        }
    }
}

#[component]
fn PaletteColors() -> Element {
    rsx! {
        div { class: "mt-4 flex w-full flex-col items-center gap-1 rounded-sm border-2 border-semantic-on-background/60 pr-2 pb-2 md:px-2",
            span { class: "font-medium", "palette colors" }
            div { class: "grid w-full gap-1 text-[.6rem] md:text-xs",
                div { class: "grid grid-cols-[repeat(13,_minmax(0,_1fr))] self-end",
                    span { class: "col-span-2" }
                    for step in PaletteStep::ALL {
                        div { key: "{step.name()}", class: "self-center justify-self-center text-center md:text-sm", {step.name()} }
                    }
                }
                for palette in PaletteName::ALL {
                    div { key: "{palette.name()}", class: "grid grid-cols-[repeat(13,_minmax(0,_1fr))] gap-[.03rem] md:gap-1",
                        span { class: "col-span-2 mx-1 self-center justify-self-center text-center break-words hyphens-auto sm:text-[.5rem] md:mx-0 md:justify-self-end md:pr-2",
                            {palette.name()}
                        }
                        for step in PaletteStep::ALL {
                            div {
                                key: "{step.name()}",
                                class: "h-8 w-full rounded-sm md:h-12",
                                background_color: "oklch(var(--colors-{palette.name()}-{step.name()}))",
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn SemanticColors() -> Element {
    use SemanticRole as Role;
    let columns = [
        [
            ("primary", Role::Primary, Role::OnPrimary),
            (
                "container",
                Role::PrimaryContainer,
                Role::OnPrimaryContainer,
            ),
        ],
        [
            ("secondary", Role::Secondary, Role::OnSecondary),
            (
                "container",
                Role::SecondaryContainer,
                Role::OnSecondaryContainer,
            ),
        ],
        [
            ("tertiary", Role::Tertiary, Role::OnTertiary),
            (
                "container",
                Role::TertiaryContainer,
                Role::OnTertiaryContainer,
            ),
        ],
        [
            ("bg", Role::Background, Role::OnBackground),
            (
                "surface-variant",
                Role::SurfaceVariant,
                Role::OnSurfaceVariant,
            ),
        ],
        [
            ("outline", Role::Outline, Role::OnBackground),
            ("outline-variant", Role::OutlineVariant, Role::OnBackground),
        ],
    ];
    rsx! {
        div { class: "mt-4 flex w-full flex-col items-center gap-2 rounded-sm border-2 border-semantic-on-background/60 px-1 pb-2 md:px-8",
            span { class: "font-medium", "semantic colors" }
            div { class: "grid w-full grid-cols-5 gap-[.1rem] md:gap-1",
                for (index , column) in columns.into_iter().enumerate() {
                    div { key: "{index}", class: "flex flex-col items-center gap-[.1rem] md:gap-1",
                        for (name , background , text) in column {
                            div {
                                key: "{background.name()}",
                                class: "flex h-14 w-14 items-center justify-center rounded-sm border-2 md:w-24",
                                background_color: "oklch(var(--colors-semantic-{background.name()}))",
                                border_color: "oklch(var(--colors-semantic-{text.name()}))",
                                color: "oklch(var(--colors-semantic-{text.name()}))",
                                span { class: "w-max overflow-hidden px-1 pb-1 text-center text-[.6rem] font-medium md:text-xs",
                                    "{name}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
