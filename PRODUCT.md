# Product

<!-- impeccable:product-schema 1 -->
<!-- Written from the README, the code and the Aurora design system, without an interview. The principles are inferred. Correct what is wrong. -->

## Platform

web

## Users

People who run their own media apps at home and use an AI app such as Claude or Codex. Many have never set up an MCP server.

They come to:

- Ask what is downloading, what is new or who is watching.
- Add a series, film or book without opening the right app first.
- Look after several apps from one chat.

## Product Purpose

Yarr lets an AI app run a person's media apps. It works when somebody can ask in one sentence and the right app does it.

## Positioning

One server for many media apps, in place of one server for each.

## Operating Context

- People meet it in 4 places: the README on GitHub and npm, the list of tools in their AI app, the answers in the chat, and the `yarr` command.
- Most of its words are read inside another app, in a chat, beside tools of other servers. They have to make sense there on their own.
- With sign-in through Google turned on, people also see a few small sign-in pages. They come from Labby's shared sign-in library, so their look is changed there and not here.

## Capabilities and Constraints

- It needs at least one media app that already runs, such as Sonarr, Radarr, Plex or Jellyfin. It does not replace them.
- Deleting asks first in the AI app. Other changes, such as adding a film, happen at once. The command line never asks.
- Words: app, series, film, book, download, library, tool. Name the media app (Sonarr, Plex) rather than saying "service".

## Brand Commitments

- The name is Yarr, and `yarr` for the command. It used to be called Rustarr; don't use that name for anything new.
- The logo shows a play button. Its colors are the same in every theme.
- The look and the wording follow Aurora, the design system of all Dinglebear projects.
- Plain English that someone who never ran a server understands. Whole sentences and sentence case. No emoji.

## Evidence on Hand

- `README.md` has real commands and settings, and `assets/` has the logo and the icons.
- There are no testimonials, user counts or benchmarks. Don't invent any.

## Product Principles

1. Say first what it does for the reader, then how to install it, then the details.
2. Say clearly what can be changed or lost before it happens.
3. A failure says what happened and what to do next.
4. Call things what each app calls them, so that people find them again there.

## Accessibility & Inclusion

- Plain English, short sentences, and one idea in each. A technical name gets a short explanation the first time.
- Every picture in the README has a text that says what it shows.
- Color or an icon never says something alone: there is always a word too.
