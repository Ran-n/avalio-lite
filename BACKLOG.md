<!--
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 17:57:25.206010
+ Revised: 	2026/12/24 18:12:14.546843
-->

# Backlog

Ideas worth keeping that aren't planned yet. Planned work lives in
`TODO.md`; nothing here is picked up by "do next". Items are light on
purpose: the full spec is written when an item is promoted to `TODO.md`,
against the code as it is then.

| To do | Backlog |
|:-----:|:-------:|
| **1** | **1** |

Next backlog number: 2

## Index

- [B1. Choose the language before there is a database](#b1-choose-the-language-before-there-is-a-database)

## Using the backlog

- Write for someone who has never seen the conversation: what happens today,
  what is wrong with it, and the result wanted.
- Number new items with "Next backlog number" (B1, B2, …), add them at the
  end, then increase that number. Deleting leaves a gap; nothing is renumbered.
- Keep the Index in file order: one `- [B<n>. title](#anchor)` line per item;
  update it whenever an item is added, retitled or deleted.
- Keep the count table above the Index equal to the items here and in `TODO.md`,
  in both files.
- Screenshots go in `docs/todo/B<n>-<slug>.png`, linked from the item.
- To build an item, promote it: it becomes a full `TODO.md` item and leaves
  this file.
- Items older than 6 months get reviewed: keep, promote or drop.

## Template

```markdown
## B<n>. <short imperative title>

**Added:** YYYY-MM-DD
**Why:** what happens today and what is wrong with it.
**Goal:** the result, as the user will see it.

### Notes
- What is already known: files involved, constraints, related items, links.
```

---

## B1. Choose the language before there is a database

**Added:** 2026-12-24
**Why:** the interface follows Windows' language until one is picked in **Settings → Appearance**, and Settings opens only once there is a database, unlocked and licensed. Someone whose Windows is in another language can't change it on the first-run, PIN and licence screens, where the texts on a forgotten PIN matter most.
**Goal:** a small language button on those three screens, with the same list as Settings. The choice is kept once there are settings to keep it in.

### Notes
- `AppState::set_language` refuses before a database is chosen; `pending_skip` in `crates/model/avalio-lite-state/src/lib.rs` shows how a choice waits for the first settings.
- `gradebook::redraw` must be skipped with no database open, or it reports that none is.
- The screens: `setup-page.slint`, `lock/lock-page.slint`, `licence/licence-page.slint`; the list: `settings/language-card.slint`.
