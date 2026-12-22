# 0006 Admit bare secret references in workflows

Status: accepted. [0007](0007-hide-flagged-lines.md) replaces whole-file withholding with
hidden lines. The approved forms still apply.

The source filter withheld every file containing the word secret. Many
deployment workflows name a secret without revealing it, so delivery
reviews could not see whether failed tests block a release.

Files under .github/workflows may contain references of the exact form
`${{ secrets.NAME }}`. The filter ignores the reference and applies every
existing rule to the remaining text. Expressions with fallbacks, indexing
or functions, names resembling pasted credentials and all other sensitive
terms still withhold the whole file. The same rule covers excerpts, the
delivery sample and citations.

Secret names now appear in excerpts and may reach the model and the saved
report.

The maintainer later approved three more forms as whole lines: a
NODE_AUTH_TOKEN key set to a bare reference, `id-token: write` and
`secrets: inherit`. Trailing text on such a line, or any other key that
contains a sensitive term, still withholds the file. For example,
`GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}` remains withheld. Widening the
exception further needs a separate decision.
