# Security Policy

## Supported versions

Security fixes are applied to the latest development version before the first
stable release. Once releases exist, the latest stable release will be the
supported version.

## Reporting a vulnerability

Please use GitHub's private security-advisory reporting for this repository. If
that is unavailable, contact the maintainers privately through the address or
contact method listed in the repository profile. Do not file a public issue
before a fix or coordinated disclosure plan exists.

Include a clear description, affected version or commit, reproduction steps,
and impact assessment. The maintainers will acknowledge reports within seven
days and keep reporters updated on validation and remediation.

## Scope

Patro is an offline CLI and does not fetch calendar data or process untrusted
network input at runtime. Relevant reports include dependency vulnerabilities,
terminal escape injection, unsafe parsing, compromised release artifacts, and
publishing-infrastructure risks.
