# Behavior

## Add a link

`python shorty.py add <url>` saves the link and prints its code.

- The link must start with `http://` or `https://`. Anything else shows `Not a link: it must start with http:// or https://` and saves nothing.
- The code is 6 random lowercase letters, `a` to `z`.
- A new code is never one that a saved link already has.
- Adding the same link again gives it another code. Both codes work.

## Open a code

`python shorty.py open <code>` prints the link. It does not start a browser.

- A code that no saved link has shows `Unknown code`.
- A link works for 30 days after it was added. After that its code shows `This link has expired`.
- Each time a link is printed, its count of opens goes up by one. A failed open does not count.

## Saved links

- Links are kept in `links.json` in the folder the command is run from. Another folder has its own links.
- If `links.json` does not exist, there are no links yet, and the first `add` creates it.
- If `links.json` exists but cannot be read, both commands show `Cannot read links.json. It was left unchanged: repair it or move it away, then try again`. The file stays as it is, because saving over it would lose every link.
- No command removes a link. An expired link stays in the file.

## Errors

- An error prints its message to stderr, prints nothing to stdout and exits with code 1.
- A missing or unknown command, or a wrong number of arguments, shows how to use `add` and `open`, and saves nothing.
