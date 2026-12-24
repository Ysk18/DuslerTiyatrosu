# 0025. Staging runs on an Azure VM, paid as you go

- **Status:** Accepted, amended by [0031](0031-staging-size-and-region.md) (size, region, price)
  and by [0039](0039-the-site-runs-main.md) (the server is production and runs `main`);
  its host name note on passkeys no longer applies ([0032](0032-passkeys-not-built.md))
- **Date:** 2026-12-02
- **Deciders:** @akifdundar (deployment owner, issue #65)

## Context

The deploy workflow, the images and the server stack were ready in November (#77), but staging
had no server (WBS-16.2 was due on 2026-11-16, issue #65). The server needs a public HTTPS
address, long-lived WebSockets, access to Supabase, TMDB and an SMTP server, and Docker
(`docs/deployment.md`, "The host"). It has to stay up until the codebase deadline
(2026-12-25) and the demo. Azure, paid as you go from a normal subscription (not the student
plan), was chosen.

## Decision

- **One Linux VM on Azure** runs the staging stack in `infra/deploy/compose.yaml` (Caddy with the web
  app, and the API). PostgreSQL and file storage stay on Supabase (ADR 0004).
- **Size and price:** `Standard_B2als_v2` (2 vCPU, 4 GiB), Ubuntu 24.04, a 32 GB Standard SSD
  and a static Standard public IP. Azure's price list on 2026-12-02 (West Europe, Linux, pay as
  you go): USD 0.0432 an hour, about USD 31.5 a month for the VM, plus USD 3.65 for the IP
  (USD 0.005 an hour) and USD 2.40 for the disk: about USD 38 a month.
- **Host name:** Azure's free name `<label>.<region>.cloudapp.azure.com`. Caddy gets a Let's
  Encrypt certificate for it, so staging needs no domain: e-mail goes through the project
  Gmail account, as ADR 0014 plans for staging before the domain. What still waits for a
  bought domain is unchanged (ADR 0014 checklist): Resend with SPF, DKIM and DMARC records,
  and passkeys and deep links in the mobile app. The domain then points at the same IP, and
  `SITE_ADDRESS`, `PUBLIC_BASE_URL` and `STAGING_HOST` change.
- **Setup as code:** `infra/azure/create-vm.sh` creates the VM with the Azure CLI, and
  `infra/azure/cloud-init.yaml` sets it up on first boot (Docker, the `deploy` user,
  `/opt/solaris`, SSH and update settings). CI checks both files.
- **Production** (WBS-16.7, `main`) is decided with WBS-16.7: either this VM also serves
  `main` or a second VM is made with the same script (about the same price again).
- **Cost control:** a budget alert on the subscription (`docs/deployment.md`). After the demo,
  deleting the resource group removes everything and stops the cost, after the steps of
  `docs/deployment.md`, "Taking staging down" (SEC-OPS-13).

## Consequences

- The deploy workflow works unchanged: it needs `STAGING_HOST`, `STAGING_USER` and the two
  secrets, which the script prints.
- The subscription is paid: the VM costs money every hour it exists, also when nobody uses it.
  Stopping it from the portal ("deallocate") stops the VM cost but takes the site down.
- Azure blocks outgoing port 25 on such subscriptions. `SMTP_URL` must use port 465 or 587
  (ADR 0014 already uses `smtps://…:465`).
- The free host name is shared ground (added 2026-12-15, SR-51, SR-52). `azure.com` names of
  other customers count as the same site, so `SameSite=Strict` does not keep them out; the
  `Origin` check on refresh and logout does (SEC-100), and the `__Host-` prefix keeps them from
  planting the refresh cookie (ADR 0034). And the name is free for anyone once the
  server is deleted. Production needs a bought domain for both reasons.
- Port 22 is open to everyone, because GitHub's runners have no fixed addresses. Passwords and
  root login are off and only keys log in (SEC-OPS-08).

## Alternatives considered

- **Azure for Students:** free credit, but registration did not work (#65), and it would hang
  on one person's student account.
- **Azure App Service or Container Apps:** run containers without a VM, but the stack is a
  Compose file with Caddy getting its own certificate and holding WebSockets; a VM runs it as
  it is, at a lower and fixed price.
- **İTÜ's servers:** the first choice in #65, but BİDB's hosting runs only PHP or .NET sites,
  not a Rust API with WebSockets.
- **Hetzner Cloud:** cheaper (about EUR 5 a month), and Ali Eren's vote in #65; Azure was
  chosen instead.
- **Oracle Cloud Always Free:** free, but with reported capacity problems.
- **A larger size (`Standard_B2s_v2`, 8 GiB):** about USD 70 a month; 4 GiB is enough for one
  API process and Caddy, and the size can be changed later with a restart.
