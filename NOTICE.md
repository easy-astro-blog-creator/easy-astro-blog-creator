# Third-party notices

The color library has [a notice of its own](crates/colorfun/NOTICE.md).

## Icons

The drawings in `src/components/icon.rs` come from [Material Design Icons](https://github.com/Templarian/MaterialDesign) by
Pictogrammers and [Material Symbols](https://github.com/google/material-design-icons) by Google. Both are licensed under the
Apache License, Version 2.0, which is printed at the end of [`crates/colorfun/NOTICE.md`](crates/colorfun/NOTICE.md).

## Libraries under the MIT License

All of this was changed: it was rewritten in Rust or adapted to this blog, and only the parts that a blog needs were kept.

- `src/styles/`: the drop-down menus, hints, switches and the carousel are based on
  <https://github.com/saadeghi/daisyui>, npm package `daisyui` 4.7.1.
- `crates/content/src/markdown/punctuation.rs`: <https://github.com/silvenon/remark-smartypants>, npm package
  `remark-smartypants` 2.1.0, and <https://github.com/retextjs/retext-smartypants>, npm package `retext-smartypants`
  5.2.0, for what is replaced by what.
- `crates/content/src/markdown/plain_text.rs`: <https://github.com/remarkjs/strip-markdown>, npm package
  `strip-markdown` 6.0.0, for what previews leave out.
- `crates/content/src/markdown/github_dark.rs`: the theme GitHub Dark by
  <https://github.com/primer/github-vscode-theme>, in the form that <https://github.com/antfu/shikiji>, npm package
  `shikiji` 0.9.19, ships in `dist/themes/github-dark.mjs`. The names for the grammars of Sublime Text were added.

The settings of images in `crates/content/src/markdown/images.rs` follow the syntax of
<https://github.com/OliverSpeir/remark-imgattr>, npm package `remark-imgattr` 1.0.3, but share no code with it.

```text
MIT License

Copyright (c) 2020 Pouya Saadeghi (daisyUI)
Copyright (c) 2014 Titus Wormer <tituswormer@gmail.com> (retext-smartypants)
Copyright (c) 2015 Titus Wormer <tituswormer@gmail.com> (strip-markdown)
Copyright (c) Matija Marohnić <matija.marohnic@gmail.com> (silvenon.com) (remark-smartypants)
Copyright (c) 2020 Primer (github-vscode-theme)
Copyright (c) 2021 Pine Wu (shikiji)
Copyright (c) 2023 Anthony Fu <https://github.com/antfu> (shikiji)

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```

## github-slugger

<https://github.com/Flet/github-slugger>, npm package `github-slugger` 2.0.0, licensed under the ISC License.

`HeadingSlugger` in `crates/content/src/slug.rs` is ported from `index.js` and `regex.js`, whose long list of characters
is replaced by Unicode classes.

```text
Copyright (c) 2015, Dan Flettre <fletd01@yahoo.com>

Permission to use, copy, modify, and/or distribute this software for any
purpose with or without fee is hereby granted, provided that the above
copyright notice and this permission notice appear in all copies.

THE SOFTWARE IS PROVIDED "AS IS" AND THE AUTHOR DISCLAIMS ALL WARRANTIES WITH
REGARD TO THIS SOFTWARE INCLUDING ALL IMPLIED WARRANTIES OF MERCHANTABILITY AND
FITNESS. IN NO EVENT SHALL THE AUTHOR BE LIABLE FOR ANY SPECIAL, DIRECT,
INDIRECT, OR CONSEQUENTIAL DAMAGES OR ANY DAMAGES WHATSOEVER RESULTING FROM LOSS
OF USE, DATA OR PROFITS, WHETHER IN AN ACTION OF CONTRACT, NEGLIGENCE OR OTHER
TORTIOUS ACTION, ARISING OUT OF OR IN CONNECTION WITH THE USE OR PERFORMANCE OF
THIS SOFTWARE.
```
