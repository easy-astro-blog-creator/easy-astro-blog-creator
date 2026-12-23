# colorfun

Generates a website theme from one color: 26 semantic colors each for light and dark mode, and five palettes with
eleven shades. It also picks random colors that are easy to tell apart.

```rust
use colorfun::{SchemeVariant, Theme};

let theme = Theme {
    primary: "#40a1e6".parse()?,
    variant: SchemeVariant::Complementary,
};
let css = theme.to_css();
```

The CSS sets properties such as `--colors-semantic-primary` for `:root` and, on screens, for `:root.dark`. Use them as
`oklch(var(--colors-semantic-primary))` or, with transparency, as `oklch(var(--colors-semantic-primary) / 0.5)`.

With Tailwind CSS v4, import [`tailwind.css`](tailwind.css). It adds utilities such as `bg-semantic-primary/50` and
`text-neutral-500`, and `prose-customTheme` for articles that use the `prose` class of `@tailwindcss/typography`.

## Random colors

Each color is far from all colors before it, and hues with a name of their own, such as green, take turns. The number
from 0 to 1 decides on the first color.

```rust
use colorfun::{Color, DistinctColors};

let colors: Vec<Color> = DistinctColors::new(0.7).take(12).collect();
```

To add a color to some that you already have, let it avoid those:

```rust
let mut colors = DistinctColors::new(0.7);
for color in existing {
    colors.avoid(color);
}
let new_color = colors.next();
```

## Origin

This is a rewrite of the TypeScript library colorFun of Easy Astro Blog Creator. Parts of it are ported from
other projects, see [`NOTICE.md`](NOTICE.md). `tests/themes.txt` contains themes with the colors that the TypeScript
library gave them.
