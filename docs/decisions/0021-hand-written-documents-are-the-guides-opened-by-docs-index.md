---
status: accepted
date: 2026-12-04
---

# Hand-written documents are the guides, opened by docs/index.md

## Context and Problem Statement

The design names the home page after the project's `README.md` and puts the project's own documents under "Guides", but left open how those documents are grouped. Trying Kanon on a project with a `README.md`, a `docs/index.md` written for its earlier MkDocs site, three documents in `docs/` and twelve in `docs/guide/`, the site took `docs/index.md` as its home page and left the README out, and showed the documents as two sections, "Documents" and "Guide". Which file is the home page, and how are the documents grouped?

## Considered Options

* `docs/index.md` as the home page when there is one, the README otherwise, and a section per folder of documents
* The README as the home page, and every document in one flat "Guides" section
* The README as the home page, and one "Guides" section opened by `docs/index.md`, with a sub-section for each folder below the one the documents share

## Decision Outcome

Chosen option: "The README as the home page, and one "Guides" section opened by `docs/index.md`", because the README is the page every reader of the repository sees first, and `docs/index.md` is the page MkDocs opens a `docs` folder with: the introduction to the documents.

* Documents keep the order of `docs.include`: a folder's documents in name order, a file where it is listed.
* A sub-section is named after its folder. Documents that all sit in one folder, such as `docs/guides`, are listed directly under "Guides".
* Links in `docs/index.md` lead to the pages their files became, from its own page.

### Consequences

* Good, because both files a project already has keep a place, and the site has one home page.
* Bad, because a project whose `docs/index.md` repeats its README shows the same text twice until it trims one.
