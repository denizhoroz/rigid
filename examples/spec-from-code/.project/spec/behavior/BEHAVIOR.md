# Behavior

A link shortener for the command line, for one person. It has two commands, `add` and `open`, and each takes exactly one value.

## Add a link

`python shorty.py add <url>` saves the link and prints its code.

- The code is 6 lowercase letters, picked at random.
- The link must start with `http://` or `https://`. Anything else shows `Not a link: it must start with http:// or https://` and saves nothing. Nothing else about the link is checked, not even whether the page exists.
- Adding the same link again gives it another code. Both codes work.
- A new code never replaces a saved link.

## Open a code

`python shorty.py open <code>` prints the link the code stands for. It does not start a browser.

- Each time a link is printed, its count of openings goes up by one. No command shows the count.
- A code that was never given out shows `Unknown code`.
- A link works for 30 days after it was added. Opening it does not extend that time. After that its code shows `This link has expired`, and the count stays as it is.

## Where links are kept

- Links are saved in `links.json`, in the folder the command is run from. Run from another folder, the command sees that folder's links only.
- If there is no `links.json`, there are no links yet. The first `add` creates it.
- If `links.json` exists but is damaged or cannot be opened, both commands show `Cannot read links.json. Repair it, or move it away to start with no links` and leave the file as it is, because saving over it would lose every link in it.

## Errors

- Every error is a one-line message, with exit code 1, and changes no saved link.
- An unknown command, or a missing or extra value, shows how the commands are used.
