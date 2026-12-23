# Architecture

## Structure

- The program is one Python 3 script that uses only the standard library. There is nothing to install.
- It runs one command and ends. There is no server and no background process, and it does not use the network.

## Storage

- `links.json`, in the folder the command is run from, is the only storage.
- Each command reads the whole file. A command that changes a link writes the whole file back.
- There is no locking. Two commands run at the same moment can lose a change.
