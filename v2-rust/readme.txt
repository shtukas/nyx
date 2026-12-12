nyx
===

A small command-line tool for tagging directories and searching them by tag.

When a directory has been nyx'ed, it contains a file called Nyx15.json that
stores an id, a description, and a set of tags. You can then search across a
configured set of root directories for any directory whose description or tags
match a substring, and open the chosen directory in Finder.


Installation
------------

Build and install the binary to ~/Galaxy/DataHub/Binaries:

    ./release.sh

Ensure that directory is on your PATH.


Setup: you must create nyx-config.json
--------------------------------------

Before "nyx search" will work, you must create a config file at
~/nyx-config.json. nyx reads it but never creates it -- if it is missing,
"nyx search" will fail with an error.

Location
........

The file must be named nyx-config.json and live directly in your home
directory:

    ~/nyx-config.json

Format
......

It is a JSON object with a single "roots" key holding an array of absolute
directory paths:

    {
        "roots": ["/root1", "/root2"]
    }

- roots (array of strings, required) -- the directories to search. Each entry
  is walked recursively when "nyx search" runs. Use absolute paths.

Creating it
...........

To get started, create the file with your own roots, for example:

    cat > ~/nyx-config.json <<'EOF'
    {
        "roots": ["/Users/me/Projects", "/Users/me/Notes"]
    }
    EOF

Then verify it parses (optional):

    python3 -m json.tool ~/nyx-config.json

Purpose
.......

nyx-config.json tells "nyx search <search_pattern>" where to look. For each
root, the tool recursively scans the tree for Nyx15.json files and collects the
directories whose description or tags match the search pattern.

- Roots that do not exist (e.g. an unmounted drive) are skipped with a warning
  rather than causing an error, so you can list roots that are only sometimes
  available.
- Scan results are cached at /tmp/nyx-cache.json for 20 minutes to keep
  searches fast. Any edit to a Nyx15.json (via "nyx init", "nyx set",
  "nyx add", or "nyx tags") invalidates that cache, so the next search rescans
  the roots and reflects your changes.

Example
.......

If ~/nyx-config.json contains:

    {
        "roots": ["/Users/me/Projects", "/Volumes/Archive/Code"]
    }

then "nyx search rust" walks both ~/Projects and /Volumes/Archive/Code
(recursively) and lists every tagged directory under them whose description
or tags contain "rust".


Per-directory file: Nyx15.json
------------------------------

Created by "nyx init" inside a directory you want to tag. It looks like:

    {
      "id": "3f1c9e2a-...",
      "description": "My project",
      "tags": ["rust", "cli"]
    }

- id          -- a UUID generated at init time; it unambiguously identifies the
                 directory.
- description -- free text, shown in search results and searched by "nyx
                 search". Set at init time and editable later with "nyx set
                 description".
- tags        -- a list of strings used for searching.


Commands
--------

    nyx init <description>   Create Nyx15.json in the current directory, using
                             the given description. The description is
                             required; quote it if it contains spaces.
    nyx set description      Edit the description (prompted, pre-filled with
                             the current value).
    nyx add tag              Prompt for a tag and add it.
    nyx tags                 Interactively list tags; select one to remove, or
                             pick "Add tag..." to add one.
    nyx search <search_pattern>
                             Search all configured roots for directories whose
                             description or tags contain <search_pattern>
                             (case-insensitive substring), then open the
                             selected one in Finder.

All commands except "search" operate on the Nyx15.json in the current
directory; you never pass a path.

Init
....

"nyx init" takes the description as a required argument. For example:

    cd ~/Projects/my-app
    nyx init "My Rust app"

This creates ./Nyx15.json with a fresh id, the given description, and an empty
tags list. If Nyx15.json already exists, init refuses to overwrite it.

Search
......

"nyx search rasha" returns every directory whose description or tags contain
"rasha" as a substring, case-insensitively. Results are shown as
"<description> -- <path>"; selecting one prints its id and opens the directory
in Finder via "open".
