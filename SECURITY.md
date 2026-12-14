# Security policy

AegisMANET may carry SOS alerts, medical information and the locations of vulnerable
people. We take reports seriously and are grateful for them.

## Reporting a vulnerability

Please report vulnerabilities **privately** through GitHub:
**Security → Report a vulnerability** on this repository
([private vulnerability reporting](https://docs.github.com/en/code-security/security-advisories/guidance-on-reporting-and-writing-information-about-vulnerabilities/privately-reporting-a-security-vulnerability)).

Please don't open a public issue, discussion or pull request for a vulnerability.

A useful report says what is affected (crate, version or commit), how to reproduce it,
and what an attacker could do with it. Proof-of-concept code is welcome.

## What to expect

AegisMANET is maintained by volunteers, so these are aims rather than guarantees:

- acknowledgement within 7 days;
- a first assessment within 30 days;
- a fix or mitigation, then a GitHub security advisory crediting you (unless you prefer
  not to be named). We ask for up to 90 days before public disclosure, and will agree a
  date with you.

## Scope

In scope: everything in this repository, including the reference node firmware, secure
boot and TrustZone partitioning, key storage on the node, debug-port lockdown, and the
radio legality controls in firmware (for example, a way to make a node encrypt on amateur
bands or transmit outside its licence profile). Issues in the protocol, routing core or
desktop daemon belong to [aegismanet](/security/advisories/new).

Out of scope: radio jamming of the physical channel, which no protocol can prevent, and
issues in third-party dependencies that are already public (please report those
upstream; we track them through RustSec).

## Supported versions

AegisMANET is pre-release. Only the latest commit on `main` gets security fixes.
