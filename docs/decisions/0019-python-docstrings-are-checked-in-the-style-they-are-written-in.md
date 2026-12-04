---
status: accepted
date: 2026-12-04
---

# Python docstrings are checked in the style they are written in

## Context and Problem Statement

Kanon checks Python docstrings with pydoclint, which reads one style: Google, NumPy or Sphinx, set by `[tool.pydoclint]` in `pyproject.toml`, with NumPy as its default. Trying Kanon on a project written with Google-style docstrings and no such setting, `kanon check` found no violation: read as NumPy, a Google docstring has no sections, and pydoclint skips a docstring without sections. Eight real mismatches went unreported. Which style should a docstring be checked in?

## Considered Options

* The style `[tool.pydoclint]` sets, as pydoclint has it
* One style fixed by Kanon for every project
* The style `[tool.pydoclint]` sets, with a violation for a docstring written in another
* The style each file's docstrings are written in, `[tool.pydoclint]` for a file whose docstrings have no sections

## Decision Outcome

Chosen option: "The style each file's docstrings are written in", because a project's docstrings then get checked whatever style it uses, without a setting to get right first, and a mismatch between the setting and the code can no longer hide every violation.

* A file's style is the one whose sections its docstrings open most: `Args:` for Google, `Parameters` underlined for NumPy, `:param` for Sphinx.
* A file whose docstrings have no sections is checked in the style `[tool.pydoclint]` sets, or NumPy.

### Consequences

* Good, because adopting Kanon asks for no docstring setting.
* Bad, because a file mixing styles is checked in its main one, and its other docstrings are reported as if they were missing sections.
