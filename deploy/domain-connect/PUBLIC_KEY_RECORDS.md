# Domain Connect public key records

Publish these two TXT records in the `nosdesk.com` zone (Cloudflare) before asking
any DNS provider to enable the templates. They hold the public half of the
production signing key (`~/.config/nosdesk/domain-connect/prod-signing.pub`),
which signs every apply URL.

| Type | Name | Content |
|---|---|---|
| TXT | `_dcpubkeyv1.domainconnect` | `p=1,a=RS256,d=MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEArq+MWl0HZIcfWta+AsyVgHbpbhwmfYN8IihAnly191T1uHaq9SupNQT6Y3i6KZJ+Gz/M4QtcbwtUZMv51sQEK8HAaMw+IYLbfByCo4IUWrSZu9+Beolts9XcoL6jBIscWYzdsuKjvTY9cf+xxoI2Dy6q` |
| TXT | `_dcpubkeyv1.domainconnect` | `p=2,a=RS256,d=lTuEP2gWpwgHQiH/yBo8DiHEAN/IkxzuejyXulZEXBBFj/E7C87IUbJb5WIXCGqYSUESdcAIsUrokALwmWgBG6jz2Hx2cv+pQjXaKwHcvkRVk/dS9wJhZ21Z5QDFY/u2mSwyVXvE+SWcKKyUqj1NDhuCD5WXfUmCq+BlRKDjTSndeLMJwbmrw2eM8pZVKwIDAQAB` |

The full name is `_dcpubkeyv1.domainconnect.nosdesk.com`. Both records share it.

- `d` is the base64 DER SubjectPublicKeyInfo from the `.pub` file, split in two.
  Each record is 210 characters, under the 255-character limit for one TXT string,
  so no record needs splitting into several strings.
- Providers fetch every TXT record at the name, sort by `p`, and join the `d`
  values. The joined value was checked against the `.pub` file's DER.
- The backend sends `key=_dcpubkeyv1` with each request, so set
  `DOMAIN_CONNECT_KEY_ID=_dcpubkeyv1` and `DOMAIN_CONNECT_SIGNING_KEY` to the
  matching private key PEM in the hosted environment.

Check after publishing:

```bash
dig +short TXT _dcpubkeyv1.domainconnect.nosdesk.com
```

To rotate, publish the new key under a new label (for example `_dcpubkeyv2`), switch
`DOMAIN_CONNECT_KEY_ID` and the key, then remove the old records once no apply URL
signed with them can still be in flight (an hour).
