# The promises of Eidnara

Eidnara has to keep each promise below. Track known gaps in the issue tracker. The words are those of the
[README](../README.md), from "One local store" and from its paragraph on what the scan knows.

- Text is redacted for secrets before it is stored. This is not kept for a secret of a shape that the scan does not know:
  that secret is stored as it stands.

  The scan knows the usual forms of the following, and can miss one: the keys of Anthropic, OpenAI, Hugging Face, GitHub,
  GitLab, npm, Google, Slack, Stripe, SendGrid and DigitalOcean, and of some other makers, and the access key IDs of AWS, a
  token behind `Authorization: Bearer`, a private key's body, a password inside a URL, and a value that stands behind a
  word such as `key=`, `token:` or `password=`. Behind `token:` or `password:` a value can be stored as it stands, also a
  long one: where no space stands ahead of it, where a comma or more text stands behind it on its line, where it begins
  with a sign such as `!`, `@` or `$`, and where it holds a bracket, a comma or a semicolon. Behind `=` a value without
  quotes can be taken only up to its first sign such as `;`, `&` or `$`, and the rest stored. A value of plain words can be
  left behind a colon and in a URL, and behind `=` where dots join the words, and a number behind `key=` and `token:`. A
  bare key of a form that it does not know, such as a client secret of Google or a webhook secret of Stripe, is stored
  word for word and can be given to later sessions.
