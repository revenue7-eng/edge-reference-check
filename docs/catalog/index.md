---
title: Catalog
layout: default
nav_order: 3
has_children: true
---

# Catalog

What each publisher issues for its own releases, and at what level. One page per
operating system. Every claim on those pages carries a source URL, the command
that reproduces it, the output we got, the revision it concerns, and the date it was observed. Every
page ends with the history of its checks.

A claim that says "not found" names where we looked; a claim that says "not
examined" means nobody has looked yet, and says so rather than implying
absence.

| System | Platform | Artifact identity | Signed | Expected measurements | L3 |
| --- | --- | --- | --- | --- | --- |
| [TactiQ OS](tactiq-os) | ROCK 5A | published | published | published | published |
| [Talos Linux](talos-linux) | bare metal | published | published | none to publish | none to publish |
| [Kairos](kairos) | bare metal | published | published | none to publish | none to publish |
| [Fedora CoreOS](fedora-coreos) | bare metal | published | published | not found | not found |
| [Ubuntu Core](ubuntu-core) | bare metal, VMs | published | published | not found | not found |
| [Torizon OS](torizon-os) | SL1680 | published | not found | not found | not found |
| [Foundries.io LmP](foundries-lmp) | none published | not found | not found | not found | not found |
| [Wind River Linux](wind-river-linux) | none published | not found | not found | not found | not found |

The platform is a column because a reference belongs to an (operating system,
platform) pair, not to an operating system. Boot measurements depend on
firmware and on the boot chain, and both are platform-specific, so a verdict
about one platform says nothing about another. Torizon OS is released for six
platform families and one of them is checked here; the column carries that
limit rather than a footnote.

The architectures each row covers are named at the top of that system's page.
They are not in the table because they do not change a verdict: when they do,
the row splits and the difference appears in the platform column itself.

Two rows say `none published` instead of naming a platform. That is not a
statement about hardware support, which in both cases is extensive: it means no
release artefact exists outside a commercial relationship, so there is no pair
to name. What closes the door differs between the two and is described on their
pages.

This table carries no dates. A verdict is established per section, not per
system: a signature can be re-checked without touching the SBOM, so one date
per row would be wrong the moment the second check happens. Dates live next to
the verdicts they belong to.

## What this table is not

It does not contain reference values. It records whether the publisher issues
them and where, and nothing more. Copying another publisher's expected
measurements into this repository would make this project a distributor of
those values, and a reader would then have to trust us as an intermediary
between them and the publisher. Avoiding exactly that is the point.

It also says nothing about any particular device. Every verdict here is about
what a publisher released, not about what a system is running. That second
question is level 1, it is answered on the reader's own hardware, and it does
not belong in this table.

## What the table says so far

Eight publishers. Six release a public artefact and assert which bytes it is,
by six different mechanisms: a Sigstore bundle over one checksum file for the
whole release, a Sigstore bundle over each artefact's own checksum file, a
detached signature per artefact, a detached OpenPGP signature over the
checksum file, a keyless certificate bound to a release workflow, and digest
sidecars with no signature at all. Five of those six sign the assertion. One
does not, and a reader who sees a directory full of digests can easily miss
that, which is why the table separates identity from signature.

Two release nothing a person outside a commercial relationship can fetch, so
for them there is nothing to check at all. Those rows are empty across the
board, and they are in the table because this shape is common and a catalog
that showed only publishers with something to show would misrepresent the
market. They arrived there differently: one moved its artefacts into
per-customer factories, the other used to serve prebuilt binaries from a public
page that now forwards to marketing. For both, every public repository of every
public organisation was enumerated before the row was written.

On the second half of level 2, seven of the eight do not issue the boot
measurements a device of that platform should produce. Where the mechanism is
documented, it computes the sealing target on the device at installation, or
generates it per image under a key the operator or the customer holds. The
eighth is TactiQ OS, the system this project's authors build. Its row is
filled from its own releases under the same rules as every other row, and the
check history on its page shows when each verdict changed.

So the column that decides whether a person can check a running system against
its publisher is empty for every system in the catalog except the one its
authors build. That is still the finding. A reader should weigh it
accordingly: a catalog whose only filled row belongs to its authors is a weaker
witness than one where their own row is empty. What makes it testable is that
every `not found` on the other pages says where we looked.

## The columns

- **Artifact identity**: the publisher asserts, at a stable URL, which bytes
  were released.
- **Signed**: that assertion is signed, so it proves who produced the artefact
  and not only that the download was intact. Identity and signature together
  are the first half of level 2.
- **Expected measurements**: the publisher issues the boot measurements a
  device of this platform should produce. This is the second half of level 2,
  and it is recorded separately because a publisher can do the first without
  the second, and five of the six here do exactly that.
- **L3 reference set**: a signed reference set with a documented format, plus
  a way for the device to produce a signed attestation envelope.

## The verdicts

| Verdict | Means |
| --- | --- |
| `published` | Found at a stable URL of the publisher, for the revision named with the verdict. |
| `not found` | Looked at named URLs for that revision, did not find it. |
| `not examined` | Nobody has looked yet. Not a statement about the publisher. |
| `none to publish` | The mechanism leaves the publisher nothing to issue. This is a classification made by this project; the observation it rests on is in the section. |
| `not yet` | This project's own system, work not done. |

A verdict is true for the revision it names. Publishers change what they
release, so a verdict that does not name its revision is a claim this project
cannot support. The date records when the outside world was observed.

## Adding a system

Open an issue with the URLs you checked, the revision they served, and the date you checked them. Systems
are added one at a time, each with its own commit, so that the history of every
claim is one `git log -p` away.
