To: domain-connect@cloudflare.com
Subject: Domain Connect onboarding: nosdesk.com (email-dkim, email-dmarc)

Hello,

We'd like Cloudflare to enable two Domain Connect templates for Nosdesk, a helpdesk
that sends ticket mail from each customer's own domain. The templates were merged
into the Domain Connect Templates repository:

1. Templates
   - nosdesk.com / email-dkim: <GITHUB_LINK_TO_nosdesk.com.email-dkim.json>
   - nosdesk.com / email-dmarc: <GITHUB_LINK_TO_nosdesk.com.email-dmarc.json>

   email-dkim adds one TXT record at `%selector%._domainkey` holding the customer's
   DKIM public key (about 410 characters, 2048-bit RSA). Each key has its own
   selector, and we don't offer it when another record already sits at that name. email-dmarc adds
   `v=DMARC1; p=none;` at `_dmarc`. We only offer email-dmarc after our own DNS
   check finds no DMARC record, since conflict matching isn't applied on Cloudflare.

2. syncPubKeyDomain TXT records
   - syncPubKeyDomain: `domainconnect.nosdesk.com`
   - Public key records: `_dcpubkeyv1.domainconnect.nosdesk.com` (two TXT
     records, `p=1` and `p=2`, `a=RS256`). Every apply URL is signed, with
     `key=_dcpubkeyv1` and `sig` as the last parameter.

3. Logo
   - SVG: https://nosdesk.com/favicon.svg
   - PNG, if needed: https://nosdesk.com/favicon-512x512.png

4. Proxy status
   - Not applicable. Both templates contain only TXT records, with no A, AAAA or
     CNAME records.

5. Test account
   - Cloudflare account ID for testing: <ACCOUNT_ID or remove this item>

Redirects return to `https://app.nosdesk.com/`, inside the signed request.

Thank you,
<NAME>
Nosdesk
