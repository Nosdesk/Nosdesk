# Add nosdesk.com email-dkim and email-dmarc templates

## Description

Nosdesk is a helpdesk that sends ticket mail from the customer's own domain. Each
customer domain gets its own 2048-bit RSA DKIM key, and the customer publishes the
public half as one TXT record at `<selector>._domainkey.<domain>`. Each key has its
own selector (`nd-` and 8 hex digits of the key's hash), so a new key never lands on
a name an older key's record still holds.

- `nosdesk.com.email-dkim.json` publishes that TXT record at
  `%selector%._domainkey`. The value is `v=DKIM1; k=rsa; p=%dkim%`, about 410
  characters with a 2048-bit key. Nosdesk doesn't offer it when another record
  already sits at that name.
- `nosdesk.com.email-dmarc.json` adds a monitoring-only `v=DMARC1; p=none;` record
  at `_dmarc`. Nosdesk offers it only after its own DNS check finds no DMARC record
  at the domain, any parent up to its organisational domain, or the organisational
  domain, so it never sits beside or below an existing policy.

Both templates work at the apex and on a subdomain through the `host` parameter.
Requests are signed (`syncPubKeyDomain` is `domainconnect.nosdesk.com`, key
`_dcpubkeyv1`), and the synchronous flow returns to `app.nosdesk.com`. Nosdesk
signs an apply request only for an admin holding a verified address at the
domain or its organisational domain.

## Type of change

- [x] New template
- [ ] Bug fix (non-breaking change that fixes an issue in the template)
- [ ] New feature (non-breaking change that adds functionality)
- [ ] Breaking change (not backward compatible)

## How Has This Been Tested?

- [ ] Template functionality checked using the [Online Editor](https://domainconnect.paulonet.eu/dc/free/templateedit) <!-- TODO: run the four tests below, paste the links, then tick -->
- [x] Template file name follows the pattern `<providerId>.<serviceId>.json`
- [x] The resource URL in `logoUrl` is actually served by a webserver

`dc-template-linter -tolerate warn`, `-merge-or-fail` and `-logos` exit 0 on both
files. With `-cloudflare` the only findings are the expected info notes
(`syncRedirectDomain`, conflict matching and `essential` are not supported there).

## Checklist of common problems

- [x] `syncPubKeyDomain` is set
- [x] `warnPhishing` is not set together with `syncPubKeyDomain`
- [x] `syncRedirectDomain` is set because `redirect_uri` is used in the synchronous flow
- [x] No TXT record contains SPF content
- [x] `txtConflictMatchingMode` is set on every TXT record that must be unique (DKIM selector: `All`; DMARC: `Prefix` with `v=DMARC1`)
- [x] No bare variable as a full TXT record value (DKIM uses the fixed prefix `v=DKIM1; k=rsa; p=`)
- [x] No bare variable as the full `host` label (the selector variable sits under the fixed `._domainkey`, as in the guidelines' `%dkimkey%._domainkey` example)
- [x] No variable in `host` to create a subdomain (subdomains go through the `host` parameter)
- [x] `%host%` does not appear in any `host` attribute
- [x] `essential` is set to `OnApply` on the DMARC record, which the domain owner may later tighten

## Online Editor test results

<!-- Generate each link in the Online Editor: load the template, Check template,
fill in domain/host and variables, Test apply template, then Copy Markdown and
paste the link here. Use the test values below for %selector% and %dkim%. -->

Test value for `selector`: `nd-1a2b3c4d`

Test value for `dkim` (a throwaway 2048-bit SPKI public key, 392 characters):

```
MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEApy3sB/JEovPUG15xJhUpDtrIrdkoB9s+/qk+xD3ZVuxUxaFxQa2dmdSbJEHtWSmjzBRPxJo6hJ40B1GTajHc8B7M5hQqAoPkfHJT8/ycYRlCaLZ/KAkvb0H53YBiut0wE572jkrSUXGWAavBqszy5Ym6jZ1WFq30xhTBPpLWTwvgo+hpZay03TpxZC0zXbEDrRK48zPozdxrknf1yGRQ48haYyzU2u9NPUy3gFRs+iKw8ezBVXseEe1W0r8Aut6i60aZpf0BF5Hq3CQkbmEXjaO6YEWg7qgeVyUOtHfsC5hVTwJ1sT34iHt7aMpRJxJp7YICXfnUKzhRWLLx6bdXPwIDAQAB
```

- [Test nosdesk.com/email-dkim example.com/@](PASTE_EDITOR_LINK)
- [Test nosdesk.com/email-dkim example.com/mail](PASTE_EDITOR_LINK)
- [Test nosdesk.com/email-dmarc example.com/@](PASTE_EDITOR_LINK)
- [Test nosdesk.com/email-dmarc example.com/mail](PASTE_EDITOR_LINK)

Expected results:

| Template | domain / host | Record |
|---|---|---|
| email-dkim | example.com / (none) | TXT `nd-1a2b3c4d._domainkey` = `v=DKIM1; k=rsa; p=MIIB...AQAB` |
| email-dkim | example.com / mail | TXT `nd-1a2b3c4d._domainkey.mail` = same value |
| email-dmarc | example.com / (none) | TXT `_dmarc` = `v=DMARC1; p=none;` |
| email-dmarc | example.com / mail | TXT `_dmarc.mail` = `v=DMARC1; p=none;` |
