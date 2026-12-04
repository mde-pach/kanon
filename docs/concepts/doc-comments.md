# Doc comments and documents

Kanon keeps three kinds of hand-written text true: doc comments, READMEs and the project's own documents.

## Doc comments

Functions, classes and fixtures may carry the language's usual doc comments: Python docstrings, TSDoc. They are optional: a comment written only to satisfy a rule adds nothing. Where one exists, it is checked against the code it describes, so it can't document arguments that no longer exist (`doc-comment`):

- in Python, its arguments, returns and raises sections, with [pydoclint](https://github.com/jsh9/pydoclint), in the style each file's docstrings are written in (Google, NumPy or Sphinx);
- in TypeScript, its `@param` names, with [eslint-plugin-jsdoc](https://github.com/gajus/eslint-plugin-jsdoc)'s `check-param-names`.

Kanon runs these linters itself; nothing has to be installed or configured.

Doc comments are also documentation: each folder's [Code](documentation.md#code) is built from them, and a fixture's doc comment is shown at the end of the Feature pages that use it. The first sentence of a doc comment is used wherever a short summary is needed, so it is worth writing as one.

## READMEs

The project's root `README.md` is the home page of its documentation. A folder's `README.md` describes that folder: its first heading is the folder's title, its first sentence the summary shown wherever the folder is listed, and the rest opens the folder's page. A folder without one is shown with its name and its doc comment (a Python package's `__init__.py` docstring, a TypeScript file comment).

## Documents

A project's own pages, such as guides or onboarding notes, are listed under `[docs] include` in `kanon.toml` and included in the documentation as written.

## Links stay valid

Every link in a README or a document, and every `@adr-NNNN` they mention, must lead somewhere: to a file of the project or a recorded decision. The check named `broken-link` fails when one doesn't, so a moved or deleted file is noticed where it is referenced.
