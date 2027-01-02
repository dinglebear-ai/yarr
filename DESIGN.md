---
name: Yarr
description: "Logo, icons and wording of Yarr, an MCP server without screens of its own."
colors:
  tile: "#0f2a3d"
  white-line: "#eaf6fc"
  blue-line: "#29b6f6"
  dot: "#f9a8c4"
---

# Design System: Yarr

## Overview

Yarr has no screens of its own to design. This file is short on purpose: it covers the README, the logo, the tool icons, the command line and the wording. The look itself is [Aurora](https://github.com/dinglebear-ai/aurora), which all Dinglebear projects share. If this file and Aurora disagree, Aurora is right.

| For | Read |
| --- | --- |
| The rules of the design | [Aurora's design guide](https://github.com/dinglebear-ai/aurora/blob/main/DESIGN.md) |
| Every color and its job | [Aurora's color list](https://github.com/dinglebear-ai/aurora/blob/main/design/colors.json) |
| Logos, tool icons, banners | [Logos and icons](https://github.com/dinglebear-ai/aurora/blob/main/docs/logos-and-icons.md) |
| How to write | [How we write](https://github.com/dinglebear-ai/aurora/blob/main/docs/writing.md) |

If this project ever gets a page of its own, start from Aurora's parts and colors, and write down here only what is special to it.

## Colors

The four colors above belong to the logo. They stay the same in every theme, and they are not a palette for anything else: every other color comes from Aurora by its name.

## Typography

The name beside the logo is Manrope 800, drawn into the pictures. GitHub, npm and the AI app choose every other font.

## Components

- **Logo.** It shows a play button. `assets/brand/icon.svg` is the source, and `assets/README.md` lists every size.
- **Banner.** `assets/brand/banner.png`, at the top of the README.
- **Tool icons.** One [Lucide](https://lucide.dev) icon per kind of tool, in `assets/icons/`. `src/mcp/icons.rs` picks one by a word in the tool's name. AI apps load these files from `main`, so don't rename or delete one that a release still uses.
- **GitHub preview.** `.github/social-preview.png`. Someone has to upload it by hand in the repository settings when it changes.
- **Tool names and descriptions.** They are what people see most. The first sentence says what the tool does for them, and a tool that changes something says so.
- **Command line.** The output of `yarr` stays readable without color, and an error ends with what to do next.

## Words

Write for someone who has never run a server. If a friend would ask "what's that?", pick another word.

- Say what happened, then what to do about it.
- Sentence case for headings. Numerals for counts. No exclamation marks, no emoji and no slogans.
- Don't use operator, upstream, endpoint, credential, capability, expose, provision, invalid or execute. Say admin or you, server or the name of the service, address, key or password, what it can do, offer, set up, not right, and run.
- Keep a technical word where it is a real name, such as a command, a setting or a file, and show it in code type.

## Do's and Don'ts

- Do draw a changed logo, banner or icon with [Aurora's logo script](https://github.com/dinglebear-ai/aurora/blob/main/scripts/logos.mjs), not by hand.
- Do keep the logo upright and in its own colors, with room around it.
- Do give a new kind of tool its own icon, and use the same icon for the same idea everywhere.
- Don't add a screenshot, a number or a quote that isn't real.
- Don't invent colors, fonts or parts for this project.
