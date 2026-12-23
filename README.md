<img src="public/easy-abc/easyHero.png" alt="The word easy, underlined twice" style="height: 200px; width: auto; display: flex; margin-right: auto; margin-left: auto; margin-bottom: 2em; border-radius: 0.5rem;">

<h2> Easy Blog Creator </h2>

> He not busy being born is busy dying

- Create for your life and beyond with complete control of your content.
- Every post gets a color of its own, as different as possible from those of your other posts.
- Free, using open source tools and professionally respected GitHub Pages.
- Easy no-code, in-browser user experience.
- Check out a live demo -> [EasyABC Live Demo](https://shelbyjenkins.github.io/)

<img src="public/easy-abc/readme-browser-mockup-light.png#gh-light-mode-only" class="flex dark:hidden" alt="A blog on a phone and on a computer" style="height: auto; width: 90%; margin-right: auto; margin-left: auto; margin-bottom: 2em; border-radius: 0.5rem;">
<img src="public/easy-abc/readme-browser-mockup-dark.png#gh-dark-mode-only" class="hidden dark:flex" alt="A blog on a phone and on a computer" style="height: auto; width: 90%; margin-right: auto; margin-left: auto; margin-bottom: 2em; border-radius: 0.5rem;">

<h3>Your first post online</h3>

<details closed>
<summary><h2>Setup</h2></summary>

While publishing this blog requires no coding or knowledge of HTML, you will still need to press some buttons in tools used by coders. Don't worry though. We have pictures for you. You do all of this in your browser, and only once.

<h4>Your GitHub Repo</h4>

- Create a GitHub account.
- Fork [the repository](https://github.com/easy-astro-blog-creator/easy-astro-blog-creator):

<img src="public/easy-abc/readme-fork-button.png" alt="The Fork button at the top of the repository" style="width:90%; height:auto; margin-right: auto; display: flex; margin-left: auto; margin-bottom: 2em; border-radius: 0.5rem;">

- Name your repository with the format: `GITHUB_USERNAME.github.io`. <mark>This format must be used!</mark>
  - For example mine is `shelbyjenkins.github.io`.

<img src="public/easy-abc/readme-fork-name.png" alt="The form for a new fork" style="width:70%; height:auto; margin-right: auto; display: flex; margin-left: auto; margin-bottom: 2em; border-radius: 0.5rem;">

<h4>Switch on GitHub Pages</h4>

- In your GitHub repository go to the **Settings** and find the **Pages** panel.
  - Set the **Source** dropdown to **GitHub Actions**.

<img src="public/easy-abc/readme-pages-config.png" alt="The Pages panel in the settings of the repository" style="width:70%; height:auto; margin-right: auto; display: flex; margin-left: auto; margin-bottom: 2em; border-radius: 0.5rem;">

- Open the **Actions** tab and allow the workflows of your fork to run.

<h4>Personalization</h4>

- Every setting you need to change along with instructions for them is in `public/easyAbcUserConfig.toml`.
  - Open this file in your repository, click the pencil, change it and click **Commit changes**.
- Your own photo goes into the folder `public/personal-blog/images`. Use **Add file > Upload files** there. Call it `headshot.png`, or change the name at the end of `headshot_path` in the settings.

<h4>Your blog is online</h4>

- GitHub now builds your blog and puts it online at `https://GITHUB_USERNAME.github.io`. The first time takes longer than later, because everything is compiled once.
- This happens after every change, and you can watch it in the **Actions** tab. If there is a mistake in one of your files, the run gets a red cross and says what to correct. Until then your blog stays online as it was.
- Your blog starts with one post, the template. To hide it, open `public/personal-blog/blog/template/template.md` in your repository, click the pencil and change the name of the file to `_template.md`.
- When there is a new version of EasyABC, GitHub shows that your repository is behind. **Sync fork > Update branch** adds it to your blog. Never choose **Discard commits**, it removes your posts.

</details>

<details closed>
<summary><h2>Write Markdown in your browser</h2></summary>

<h4>Preview the site</h4>

- Create a codespace from your forked repo.

<img src="public/easy-abc/readme-codespace.png" alt="The Codespaces tab behind the Code button" style="width:70%; height:auto; margin-right: auto; display: flex; margin-left: auto; margin-bottom: 2em; border-radius: 0.5rem;">

- The first start takes several minutes, because the tools are installed and everything is compiled once. If you are asked whether tasks may run automatically, allow it.
- Then your blog opens in a new tab. It shows your changes as soon as you save a file.
  - If it doesn't open, click on the link in the terminal. If there is no terminal, open one and type `cargo blog dev`.

<h4>Adding your content</h4>

- Your content lives in the `public/personal-blog/blog` folder.
  - By adding a file to this folder, it will automatically be added to the blog.

```
public
  easyAbcUserConfig.toml    settings
  personal-blog
    blog                    posts
      my-first-post
        my-first-post.md
        hero.png
      template
    images                  photo
```

- To start a post, open a second terminal with the **+** button and type `cargo blog new "My first post"`. Or duplicate the folder `public/personal-blog/blog/template` and rename the folder and the `.md` file inside it to match.
- Your new blog post will now be in your browser!
  - The template has more instructions for creating new posts. You can find [a live version of it here](https://shelbyjenkins.github.io/blog/template/).
- The post's color comes from the line `color:` at the top of its file, and you can change it there. If there is no such line, the post gets a color that looks as different as possible from those of all older posts.

<h4>Working with Markdown</h4>

- Markdown is straightforward and you definitely use it in some form already. For example: Slack and Discord both use flavors of Markdown.
  - See the [general Markdown guide](https://shelbyjenkins.github.io/easy/blog/markdown-style-guide/).
  - And also the [EasyABC Markdown specifics guide](https://shelbyjenkins.github.io/easy/blog/easy-a-b-c-markdown-specifics/).

<h4>Publish</h4>

- Create a commit and push it! A few minutes later your changes are online.

<img src="public/easy-abc/readme-commit.png" alt="The source control panel with a message and the Commit button" style="width:30%; height:auto; margin-right: auto; display: flex; margin-left: auto; margin-bottom: 2em; border-radius: 0.5rem;">

</details>

<details closed>
<summary><h2>Work on your own computer</h2></summary>

- Install [Git](https://git-scm.com) and [Rust](https://rustup.rs).
- Install `dx`, the command line tool of [Dioxus](https://dioxuslabs.com):

```sh
cargo install cargo-binstall
cargo binstall dioxus-cli@0.7.12
```

- Clone your repository, open its folder in a terminal and type `cargo blog dev`.

| Command                          | What it does                                                              |
| -------------------------------- | ------------------------------------------------------------------------- |
| `cargo blog dev`                 | Shows your blog at `http://127.0.0.1:4321` and updates it while you write |
| `cargo blog new "My first post"` | Starts a new post                                                         |
| `cargo blog check`               | Looks for mistakes in your settings and posts                             |
| `cargo blog build`               | Writes the finished site to the folder `dist`                             |
| `cargo blog preview`             | Builds the finished site and shows it on your computer                    |

`dx` sends anonymous usage statistics to its makers. Set the environment variable `TELEMETRY` to `false` if you don't want that.

</details>

<details closed>
<summary><h2>Move a blog from the Astro version</h2></summary>

- Your posts and pictures stay as they are, and so do the addresses and dates of your posts. Everything else is replaced by the new version. So is the template, if your blog still has the folder `public/personal-blog/blog/template`.
- Commit all your changes. Then open a new terminal in your codespace and type:

```sh
git fetch https://github.com/easy-astro-blog-creator/easy-astro-blog-creator main
git merge --strategy ours --no-commit FETCH_HEAD
git restore --source FETCH_HEAD --staged --worktree -- . ':!public/personal-blog'
[ -d public/personal-blog/blog/template ] && git restore --source FETCH_HEAD --staged --worktree -- public/personal-blog/blog/template
git commit -m "Move to the new version"
```

- Your settings are now in `public/easyAbcUserConfig.toml`. They have almost the same names as before, so copy the values over by hand. This shows the old ones:

```sh
git --no-pager show HEAD^1:public/easyAbcUserConfig.ts
```

- Commit and push. Then delete the old codespace and create a new one, because the old one does not have the new tools.
- `cargo blog check` finds mistakes in your settings and posts, but it does not notice settings that you forgot to fill in.
- Do not use **Sync fork > Discard commits** on GitHub. It removes your posts.

</details>

<details closed>
  <summary><h2>Why</h2></summary>

  <h4>No Paywalls and Walled Gardens.</h4>

- Blogging platforms like Medium put your posts behind a paywall. Others like Substack and Dev.to might someday do the same.
- LinkedIn and other social media are in the business of controlling your content. It can make organic discovery of your content via SEO difficult or impossible.

  <h4>GitHub and Git is pretty great!</h4>

- Git gives you a higher level of version control (saving), remote editing, and redundancy.
- You maintain complete control of your work to share, edit, or export for other platforms.
- GitHub Pages are free (for now), but because it's built on Git you can export to another provider easily.

  <h4>It's more professional.</h4>

- A GitHub Page is considered _safe_ to click on as a common, well known, non-paywalled service.
- You can use your own domain name and your own styling to really create something unique.

  <h4>It's fun!</h4>

- If you are comfortable with not understanding _everything_, it's an enjoyable experience to create and learn.
- It's actually really easy (30m-60m).

> I met a traveller from an antique land  
> Who said: Two vast and trunkless legs of stone  
> Stand in the desart. Near them, on the sand,  
> Half sunk, a shattered visage lies, whose frown,  
> And wrinkled lip, and sneer of cold command,  
> Tell that its sculptor well those passions read  
> Which yet survive, stamped on these lifeless things,  
> The hand that mocked them and the heart that fed:  
> And on the pedestal these words appear:  
> "My name is Ozymandias, King of Kings:  
> Look on my works, ye Mighty, and despair!"  
> No thing beside remains. Round the decay  
> Of that colossal wreck, boundless and bare  
> The lone and level sands stretch far away.  
> — <cite>Percy Shelley, [Ozymandias](https://en.wikipedia.org/wiki/Ozymandias)</cite>

</details>

## Additional Documentation

### Creating Posts

- [Template and guide to creating posts](https://shelbyjenkins.github.io/blog/template/)

### Markdown

- [General Markdown guide](https://shelbyjenkins.github.io/easy/blog/markdown-style-guide/)
- [EasyABC Markdown specifics guide](https://shelbyjenkins.github.io/easy/blog/easy-a-b-c-markdown-specifics/)

### Design

- [colorfun, a theme from one color](https://github.com/easy-astro-blog-creator/easy-astro-blog-creator/blob/main/crates/colorfun/README.md) and its [live demo](https://shelbyjenkins.github.io/easy/theme/)
- [Tailwind Dark Mode: With or Without Javascript](https://shelbyjenkins.github.io/easy/blog/light-dark-modes/)
- [Astro content collections in external directories with symlinks](https://shelbyjenkins.github.io/easy/blog/non-src-astro-content-collections/), for the Astro version
- TODO: Reading time utility
- TODO: Automatically adding post modification dates
- TODO: Automatically generating post descriptions

### Code

The blog is a [Dioxus](https://dioxuslabs.com) app written in Rust. `cargo blog build` turns every page into plain HTML. Only the theme page loads WebAssembly, because readers can change its colors.

| Folder                                                                                                                | What is in it                                                                            |
| --------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| [`src`](https://github.com/easy-astro-blog-creator/easy-astro-blog-creator/tree/main/src)                             | The pages with their styles and scripts, and the program that writes them to disk        |
| [`crates/content`](https://github.com/easy-astro-blog-creator/easy-astro-blog-creator/tree/main/crates/content)       | Reads the settings and posts, converts Markdown and pictures, makes the feed and sitemap |
| [`crates/colorfun`](https://github.com/easy-astro-blog-creator/easy-astro-blog-creator/tree/main/crates/colorfun)     | Makes a light and a dark theme from one color, also for other projects                   |
| [`crates/cli`](https://github.com/easy-astro-blog-creator/easy-astro-blog-creator/tree/main/crates/cli)               | The `cargo blog` commands                                                                |
| [`integrations`](https://github.com/easy-astro-blog-creator/easy-astro-blog-creator/blob/main/integrations/DESIGN.md) | How Google Docs, Notion and other writing tools will publish to the blog                 |

`cargo test --workspace` runs the tests.

## Credit

This project used the [Astro Blog example](https://github.com/withastro/astro/tree/main/examples/blog) as a starting point.

Dynamic images and presets are from Oliver Speir's [remark-imgattr](https://github.com/OliverSpeir/remark-imgattr)

Code and icons from other projects are listed in [NOTICE.md](https://github.com/easy-astro-blog-creator/easy-astro-blog-creator/blob/main/NOTICE.md).
