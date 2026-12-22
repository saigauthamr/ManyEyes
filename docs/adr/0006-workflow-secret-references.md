# 0006 Admit bare secret references in workflows

Status: accepted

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
report. Common lines such as a NODE_AUTH_TOKEN key, id-token: write and
secrets: inherit remain withheld. Widening the exception needs a separate
decision.
