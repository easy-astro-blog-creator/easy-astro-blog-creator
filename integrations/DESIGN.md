# Integrations with writing tools

An integration publishes posts on the blog from another writing tool, such as an editor in the browser, Notion or
Google Docs. No integration is built yet.

## Order

1. Try a ready-made editor that works on top of a GitHub repository, such as Pages CMS or Sveltia CMS.
2. Build an editor of our own, but only if the ready-made ones fall short.
3. Notion.
4. Google Docs. It has the hardest setup for authors, and nothing else depends on it.

Pasting into an editor could make the last two unnecessary.

## How an integration works

An integration saves the same files in the blog's repository that an author would write by hand: a folder in
`public/personal-blog/blog` with a Markdown file and its pictures. Saving them starts the usual deployment.

The blog does not know where a post comes from. Its code and settings contain nothing for an integration, so each one
can be added, changed and removed on its own. Each integration has a folder of its own here, such as `google-docs`.

An editor writes Markdown directly. Any other writing tool converts its documents to Markdown itself, and the
integration corrects the result and adds what is missing. It does not contain a converter: that takes thousands of
lines, has to guess what the tool already knows about its document, and breaks when the tool changes. A tool without a
Markdown export needs a new decision.

## Rules for every integration

- A new post gets its address from the title. It keeps the address when the title changes, so that links stay valid.
- An update replaces the title, the description, the text and the pictures. All other settings at the top of the post
  stay as they are, such as its publish date and its color.
- The integration leaves the color of a new post to the blog, which gives every post one of its own.
- The document is the source. An update overwrites changes that were made to the text on GitHub.
- A document can take over a post that is already on the blog. This is an update like any other.
- The integration only replaces or deletes pictures that it has saved itself. Other files next to the post stay.
- The integration writes the publish date and the date of the last change in the author's time zone. The blog would
  otherwise take the last change from Git, which can be a day off because GitHub's servers use UTC.
- The document remembers its post, not the other way around. The repository is usually public, and the link or number
  of a document can be enough to open it.
- Comments and open suggestions never reach the repository, because everybody could read them there.
- An update is one commit. If the repository has changed in the meantime, the integration starts again from the newest
  version.
- The author sees in the writing tool whether the post is online. If the deployment fails, the blog stays as it was.

## Editor in the browser

The author opens a web page, connects GitHub once, and writes, changes and publishes posts there. Nothing has to be
installed. Text from Google Docs, Notion or Word is pasted. From then on the post is edited in the editor, not in the
document that it came from.

A ready-made editor has to pass these checks on a copy of a blog:

- It finds the posts, each in a folder of its own with its pictures, and saves new ones the same way.
- It keeps every setting at the top of a post, also those that it does not know.
- It does not change Markdown that the author has not touched, such as `(class:'small')` behind a picture and HTML tags.
- Pasted text keeps its headings, links, bold, italics and lists. What happens to pasted pictures?
- It asks for access to the blog's repository only, and works on a phone.

An editor of our own would be a web page around an existing open-source editor for formatted text. Writing such an
editor ourselves, in Rust or not, is by far the most work and gains nothing for the blog. Without a server, authors
probably have to paste an access token once, because a button to sign in with GitHub needs a small server.

## Google Docs

This comes last, because there is no good way to install it yet.

### Ways to install it

| Way                                | Why not now                                                                         |
| ---------------------------------- | ----------------------------------------------------------------------------------- |
| Template document with the script  | Every copy has a script of its own, so authors approve and connect it for each post |
| Own copy of the script             | Many steps, probably a warning from Google, and no automatic updates                |
| Installer that creates the script  | Authors first switch on a developer setting, and the installer may need a review    |
| Google Workspace Marketplace       | One click, but needs Google's review, a website, a privacy policy and terms         |
| Browser extension                  | One click, but needs a review by each browser's store and only works on computers   |
| Blog fetches a document by itself  | Everybody with the link can read the document, and there is no button next to it    |

Reconsider this when an editor turns out not to be enough, or when Google makes installing easier. The rest of this
section describes the add-on, which all ways apart from the last two share.

### The add-on

An add-on written in Apps Script shows a **Publish** button next to the document. It runs in the author's own Google
account and has an access token for the blog's repository. No other service is involved.

Google's Markdown provides the text: headings, lists, checklists, tables, links, bold, italics, strikethrough, code
and the pictures themselves. The add-on asks the document for everything else: which text has which style, the size,
placement and alt text of each picture, superscript, subscript, underlining and open suggestions.

| In the document                               | In the post                                       |
| --------------------------------------------- | ------------------------------------------------- |
| Title style                                   | Title, otherwise the name of the document is used |
| Subtitle style                                | Description                                       |
| Picture before the text                       | Large picture at the top                          |
| Centered or italic text right below a picture | Caption                                           |
| Several lines in a code font                  | One code block                                    |
| Table with a single cell                      | Quote                                             |

The add-on matches pictures by their order, and titles, subtitles and captions by their text. Superscript, subscript
and underlining become HTML tags. They are in the middle of a line, so the add-on has to find the place again. If it
cannot, the letters stay normal.

Google mixes open suggestions into its Markdown. The add-on only publishes once the author has accepted or rejected
all of them.

Fonts, colors and links to bookmarks are left out. Markdown has nothing for them.

There is no import for files that an author downloads from Google Docs. They lack everything that the add-on asks the
document for.

## Notion

Notion also returns a page as Markdown. The integration differs from the one for Google Docs in these points:

- Notion's links to pictures stop working after an hour, so the integration downloads the pictures at once.
- Notion has its own tags, for example for columns, callouts and colors. The integration turns them into something that
  the blog can show, or removes them.

## Other tools

A program that saves Markdown files needs no integration. It can open the folder with the posts directly.

## Planning

### What to do for Google Docs

- Create a test document with everything from the table above, and also several pictures, one picture used twice, a
  cropped picture, a picture with text beside it, a footnote, an equation, a drawing, a comment and a suggestion. Save
  its Markdown and what the Docs API says about it. This only works in the Google account that owns the document.
- Answer the research questions below with the test document.
- Choose how authors install it.
- Write the add-on: connect it to the repository, publish, update and take a post offline.
- Write the setup guide, and link it from the main README and the template for posts.

### Decisions to make for Google Docs

- Picture sizes: the exact width from the document, or the nearest of the classes `small`, `medium` and `large`.
- Text beside a picture: how this looks on the blog, especially on phones. There is no class for it yet.
- Taking a post offline: hide it with an underscore in its name, or delete it.

### Research questions

- What does Google's Markdown contain of subtitles, captions, footnotes, alt texts, equations, drawings and comments?
- Does it contain a cropped picture as a whole? Then the part that the author has cut off would become public.
- Is the add-on fast enough for a document with many pictures? Google stops it after 30 seconds.
- Does a commit that the add-on makes with the author's token start the deployment? According to GitHub, only commits
  made with a workflow's own token do not.
- Where does the integration for Notion run, and what starts it? Notion hosts small programs itself, called Workers,
  like Google does with Apps Script. A workflow in the repository that runs by schedule or by click would work too.

### Interfaces

- Google Drive API: `files.export` with `text/markdown`, at most 10 MB.
- Google Docs API: `documents.get`. The permission `drive.file` is enough for both. It only covers documents that the
  author opens with the add-on.
- GitHub GraphQL API: `createCommitOnBranch` saves all files in one commit. Its `expectedHeadOid` detects changes that
  were made in the meantime. The token needs write access to the contents, and read access to the actions to see
  whether the post is online.
- Notion API: `GET /v1/pages/{page_id}/markdown` with `markdown_version=v2`.
