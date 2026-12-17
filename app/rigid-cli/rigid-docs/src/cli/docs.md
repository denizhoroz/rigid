# The docs command

The `docs` command prints this documentation in the terminal:

```bash
rig docs
```

With no page, it lists every page with its title:

```text
$ rig docs
introduction        Introduction
guide/installation  Installation
...
cli/form            The form command
format/issue        Issue
```

The pages are compiled into the binary, so they always match the installed version, and they work offline. Agents read them when a command fails or a rule is unclear. `docs` works in any folder, even before `rig init`.

#### Specify a page

Pass a page name to print that page as Markdown:

```bash
rig docs cli/form
rig docs workspace
```

- A page's name is its path in the documentation without `.md`; a trailing `.md` is accepted too. A folder's first page is named after the folder (`cli`, `format`); the first page of all is `introduction`.
- The last part of a name is enough when only one page has it: `workspace` prints `guide/workspace`. `form` matches both `cli/form` and `format/form`, so it fails and names both.
- An unknown page fails with a hint to run `rig docs`.

Links inside a page point to other pages by file path, like `../format/form.md`: read them with `rig docs format/form`.

#### `--book`

Opens this documentation as a book in your browser:

```bash
rig docs --book
# Opened <temp folder>/rigid-docs-0.1.0/index.html
```

The HTML book is compiled into the binary too. `rig` writes it into a folder named after its version in your system's temporary folder, then opens `index.html`. If no browser can be opened, it prints the path to open yourself. Giving a page together with `--book` is a usage error.
