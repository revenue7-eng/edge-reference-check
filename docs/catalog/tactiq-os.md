---
title: TactiQ OS
layout: default
parent: Catalog
nav_order: 1
platforms: Radxa ROCK 5A (RK3588S)
l1: not yet
l2_identity: published
l2_measurements: published
l3: published
last_checked: 2026-12-28
---

# TactiQ OS

Pairs covered by this page: TactiQ OS on Radxa ROCK 5A (RK3588S).

This is the system maintained by this project. It appears here on the same
terms as any other, is described in the same words, and is not marked up for
being ours. Two of the sections below record defects found while running this
catalog's own procedure against our own release.

Verdicts refer to release `v2.1.0-rc16` and were last re-established against it
on 2026-12-28. The page was keyed to `v2.1.0-rc15` from 2026-12-04 until then, to
`v2.1.0-rc14` from 2026-10-13, to `v2.1.0-rc13` from 2026-09-28, to
`v2.1.0-rc11` from 2026-09-22, and to `v2.1.0-rc10` before that. What changed with `v2.1.0-rc11` was the Expected
measurements column: the publisher now issues the boot measurements a
device of this platform is expected to produce, together with the inputs and
the program that recompute them. Published artefacts are never replaced after
the fact, so the assets of the earlier tags still behave as the earlier
versions of this page described.

## How to find the release at all

`/releases/latest` does not resolve to a release. Every release of this system
is marked as a pre-release, so the conventional entry point redirects to the
list and a reader following it gets nothing.

```sh
curl -sI https://github.com/revenue7-eng/tactiq-os/releases/latest | grep -i ^location
```

Our output, from a live source with no revision, observed 2026-10-13:

```
location: https://github.com/revenue7-eng/tactiq-os/releases
```

The redirect goes to `/releases`, not to a tag. Tags have to be read from the
list instead; the most recent at the last pass is `v2.1.0-rc16`, read from the
repository's tag list with `git ls-remote --tags`. On 2026-12-04 and on
2026-12-28 the request above could not be made from our network (the proxy
answered 403), so the redirect was not re-observed against `v2.1.0-rc15` or
`v2.1.0-rc16`. This is a defect in how
this system publishes, recorded here rather than quietly worked around.

The publisher's README states that `latest` is not used while every release is
a candidate, that verification addresses a named tag, and that the rule is
lifted at general availability. That documents the behaviour; it does not
change it. A reader arriving at an empty `latest` can now find out why from the
publisher rather than from us. The empty redirect itself stands until a release
that is not a candidate is published, and it has now been observed against
five tags.

## Integrity

`published`, established 2026-09-13, re-established against `v2.1.0-rc16` on
2026-12-28. The release carries `SHA256SUMS` covering twenty-eight artefacts,
including the image, the kernel, the device tree, the SBOM, the CVE reports of
the image and of the bootloader, an OTA bundle, a verity reference, a
build-configuration snapshot, the coverage manifest, the boot measurement
reference with its inputs, the signed reference integrity manifest, and the L3
evidence archive with its procedure and script.

```sh
B=https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16
curl -sL $B/SHA256SUMS -o SHA256SUMS
wc -l < SHA256SUMS
sha256sum SHA256SUMS
```

Our output against `v2.1.0-rc16`, observed 2026-12-28:

```
28
83c242741e8c5b6d29a59199eb6b20c4fd876da1876707d833a58d29245b7e01
```

The checksum file does not list itself, its signature or its certificate, which
is correct: those are verified by the signature, not by the list.

Against `v2.1.0-rc15` the list keeps twenty-eight entries, four of them renamed
with the tag: `VERIFY-L3-rc16.md`, `check-layers-rc16.txt`,
`coverage-rock5a.v2.1.0-rc16.yaml` and `l3-evidence-rc16.tar.gz`. With
`v2.1.0-rc15` the script fixed to one release, `verify-l3-rc14.sh`, had been
replaced by `verify-l3.sh`, which takes the release tag as an option.

`v2.1.0-rc14` had five artefacts new against `v2.1.0-rc13`, which carried twenty-three.
`l3-evidence-rc14.tar.gz`, `VERIFY-L3-rc14.md` and `verify-l3-rc14.sh` are the
device evidence and the procedure that checks it, described under L3 reference
set below; in `v2.1.0-rc13` they were attached to the release outside the
signed list. `cve-loader-rock5a.sbom-cve-check.yocto.json` is a CVE report for
the bootloader, which the image report does not cover. `check-layers-rc14.txt`
is the publisher's check of the layer set the build used against its lock file.
`v2.1.0-rc13` in turn added three artefacts to the twenty of `v2.1.0-rc11`.
`rim-rock5a.json` and `rim-rock5a.json.p7s` are the signed reference
integrity manifest described under L3 reference set below;
`tactiq-release-rock5a` is a short text file naming the version, the build
machine and the release tag. The coverage manifest is renamed with the tag.
`v2.1.0-rc11` in turn added seven artefacts to the thirteen of `v2.1.0-rc10`:
six belonging to the boot measurement reference, and `buildinfo-rock5a.json`,
a snapshot of the build configuration that produced the release.

`verity-rock5a.params` is still released. It carries the root hash of a
dm-verity tree over the image, which lets a consumer check blocks rather than
the whole file. This catalog holds no reference values of its own, so the file
is named and located here, not copied. It does not end with a newline: a copy
that acquires one hashes differently and looks like a mismatch when nothing is
wrong.

What that file is not is covered under Expected measurements below.

## Signature

`published`, established 2026-09-13, re-established against `v2.1.0-rc16` on
2026-12-28. `SHA256SUMS` is signed with a keyless Sigstore certificate issued
to the release workflow, and the signature verifies with nothing but `openssl`.

The certificate is served as PEM, as it has been since `v2.1.0-rc10`. The
signature asset is base64-encoded, so the two assets of the same signing event
need different handling: the commands below decode one and not the other.

```sh
B=https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16
curl -sL $B/SHA256SUMS -o SHA256SUMS
curl -sL $B/SHA256SUMS.workflow.pem -o cert.pem
curl -sL $B/SHA256SUMS.workflow.sig | base64 -d > sig.der
openssl x509 -in cert.pem -noout -ext subjectAltName | tail -1
openssl x509 -in cert.pem -noout -issuer
openssl x509 -in cert.pem -noout -dates
openssl x509 -in cert.pem -pubkey -noout > pub.pem
openssl dgst -sha256 -verify pub.pem -signature sig.der SHA256SUMS
```

Our output against `v2.1.0-rc16`, observed 2026-12-28:

```
URI:https://github.com/revenue7-eng/tactiq-os/.github/workflows/release-sign.yml@refs/tags/v2.1.0-rc16
issuer=O = sigstore.dev, CN = sigstore-intermediate
notBefore=Dec 25 10:33:34 2026 GMT
notAfter=Dec 25 10:43:34 2026 GMT
Verified OK
```

The certificate is valid for ten minutes. That is the point of keyless signing:
there is no long-lived private key to steal, and the evidence that the
signature was made inside that window lives in the transparency log rather than
in the certificate.

The identity in the certificate is the release workflow at the tag, not a
person. A reader checking this system should pin that identity: a signature
made by any other workflow, or from a branch instead of a tag, is a different
claim even though it verifies. The identity moves with the tag, so the URI
above names `v2.1.0-rc16` and a check against another release will name that
release instead.

## SBOM

`published`, established 2026-09-13, re-established against `v2.1.0-rc16` on
2026-12-28. `sbom-rock5a.spdx.json` is released alongside the image and is
covered by `SHA256SUMS`, so it is inside the signed set rather than sitting
next to it.

```sh
B=https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16
curl -sL $B/sbom-rock5a.spdx.json -o sbom.json
sha256sum sbom.json
grep sbom-rock5a.spdx.json SHA256SUMS
```

Our output against `v2.1.0-rc16`, observed 2026-12-28: the digest matches the line in `SHA256SUMS`.

```
a4b7c0d5803772702a441ec1c9a0f36dcb91e68f3e103db65affbc8271e4ba4f  sbom.json
a4b7c0d5803772702a441ec1c9a0f36dcb91e68f3e103db65affbc8271e4ba4f  sbom-rock5a.spdx.json
```

## Transparency log

`published`, established 2026-09-13, re-established against `v2.1.0-rc16` on
2026-12-28. The signing event is recorded in the public Rekor log and can be
looked up from the digest alone, without the release page and without this
project.

```sh
H=$(curl -sL https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16/SHA256SUMS | sha256sum | cut -d' ' -f1)
curl -s -X POST -H 'Content-Type: application/json' -d "{\"hash\":\"sha256:$H\"}" https://rekor.sigstore.dev/api/v1/index/retrieve
```

Our output against `v2.1.0-rc16`, observed 2026-12-28: one entry, UUID
`3f28651b144fe93cc0cea0d9ab163333f7f7d0f71639603c62c6d6895196a5d1c94e4a7c53991789`.
Fetching that entry gives log index `4583095768`, integrated 2026-12-25
10:33:36 UTC, over the same digest as above.

The integration time falls at the start of the ten-minute certificate window,
which is what ties the two together.

## Expected measurements

`published`, established 2026-09-22 against `v2.1.0-rc11`, re-established
against `v2.1.0-rc16` on 2026-12-28. The release carries
`pcr-reference-rock5a.json`: the SHA-256 values a device of this platform is
expected to report in TPM PCRs 0 to 9 after booting this release. PCRs 2, 3, 5
and 7 hold only a separator, so the layers that record something are 0, 1, 4,
6, 8 and 9. PCR 1 carries one value per A/B slot: from `v2.1.0-rc14` the
bootloader boots each slot with its own signed configuration, and the slot's
kernel command line sits in the device tree that is measured into PCR 1.

The verdict of this column is about what the publisher issues, and
`v2.1.0-rc11` was the first release of this system where anything existed to
issue: the platform now
measures its boot chain into a discrete TPM. The earlier `not yet` rested on
the absence of measurements, not on the absence of a document.

The reference is not asserted. The release also carries the inputs it is
derived from and the program that derives them, so a reader recomputes it
rather than trusting it, and the recomputation runs offline once the files are
downloaded. The bootloader of `v2.1.0-rc14` changed, and the command changed
with it: `extlinux-rock5a.conf` and `tactiq-boot-rock5a.env` are still released,
as found on the boot partition, but they take no part in the boot this
reference describes and are no longer inputs. The reference file says which
boot path it models.

```sh
B=https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16
for f in SHA256SUMS pcr-reference-rock5a.json mk-pcr-reference.py fitImage-rock5a \
         extlinux-rock5a.conf u-boot-rock5a.itb idbloader-rock5a.img \
         tactiq-boot-rock5a.env kernel-rock5a.bin rk3588s-rock-5a.dtb; do
  curl -sL $B/$f -o $f
done
sha256sum -c --quiet --ignore-missing SHA256SUMS; echo exit=$?
python3 -c 'import json; d=json.load(open("pcr-reference-rock5a.json")); print(d["format"], d["boot_path"])'
python3 mk-pcr-reference.py --fit fitImage-rock5a \
  --uboot u-boot-rock5a.itb --idbloader idbloader-rock5a.img \
  --image kernel-rock5a.bin --dtb rk3588s-rock-5a.dtb --out recomputed.json
cmp recomputed.json pcr-reference-rock5a.json; echo cmp-exit=$?
```

Our output against `v2.1.0-rc16`, observed 2026-12-28: every downloaded file matches its line in
`SHA256SUMS`, and the recomputed reference is byte-identical to the published
one.

```
exit=0
tactiq-pcr-reference/2 bootm
cmp-exit=0
```

What the reference covers, in the publisher's own words and confirmed by
reading it: the chain from the first stage bootloader to the kernel, its
command line and its device tree. The root filesystem is outside it.
That is the distinction this column exists for, and it is the reason
`verity-rock5a.params` under Integrity is a different kind of claim. A verity
root hash is a property of an artefact, recomputable by anyone holding the
file. Expected measurements are a property of a device.

Two limits a reader should carry, both stated by the publisher in
`coverage-rock5a.v2.1.0-rc16.yaml` in the same release rather than found by us:
the first-stage bootloader is the unmeasured root of the chain and the SoC
fuses are not burned, so nothing authenticates that stage; and for this release
only the slot B values have been observed on hardware. One hundred quotes from
six cold starts of one board running this release, described under L3 reference
set below, are explained by the slot B values of the signed reference. The slot
A values remain computed only. With `v2.1.0-rc15` it was slot A that was
observed, with `v2.1.0-rc14` slot B, so no release of this system has yet been
observed in both slots.

Source: <https://github.com/revenue7-eng/tactiq-os/releases/tag/v2.1.0-rc16>

## L3 reference set

`published`, established 2026-09-28 against release `v2.1.0-rc13`,
re-established against `v2.1.0-rc16` on 2026-12-28. The reference set is the
signed reference integrity manifest of the release (`rim-rock5a.json` with
`rim-rock5a.json.p7s`), which verifies to the publisher's release root. The
device half is `l3-evidence-rc16.tar.gz`: one hundred TPM quotes from six cold
starts of the release image on one board, each with its evidence bundle, the
kernel's IMA measurement list of each start, the public part of the attestation
key that signed the quotes, the endorsement key certificate of the board's TPM
with copies of its Infineon issuers, and a registration record, signed by a
separate leaf under the same root, that binds the attestation key to that
endorsement key. The registration record in the archive is
`registration-TACTIQ-BENCH-001-rc14.json`, the same registration as in
`v2.1.0-rc14`. The release carries `VERIFY-L3-rc16.md`, a procedure that uses
OpenSSL, tpm2-tools and Python and no software of the publisher, and
`verify-l3.sh`, which runs it. The script's default tag is `v2.1.0-rc14`, so a
reader checking this release must pass `--tag v2.1.0-rc16`.

Two things changed against `v2.1.0-rc15`. The quotes cover PCR 0 to 12 instead
of 0 to 9. The kernel extends PCR 10 to 12 while the system runs, so the
reference set gives no value for them: it names them, and a reader replays them
from the measurement list. And each envelope carries a challenge. The publisher
derived it from the hash of a Bitcoin block mined after the run had been
registered in its repository, so the quotes cannot have been made before that
block. `verify-l3.sh` does not check the challenge; step 6b of
`VERIFY-L3-rc16.md` does.

The released `verify-l3.sh` accepts a quote over PCR 0 to 9 alone, although the
reference set names PCR 10 to 12 as extended by the kernel. Such a quote would
match while showing nothing of what was measured after boot. All one hundred
quotes of this release cover PCR 0 to 12, so the result below stands. The
publisher's
[errata](https://github.com/revenue7-eng/tactiq-os/blob/main/docs/release-notes/v2.1.0-rc16-errata.md)
records it and names the corrected script. The in-browser check here had the same
gap, and also accepted a quote with only a part of those PCRs. It now refuses
both. Found by Capt Anil Sharma, who runs an
[independent implementation](https://ankr.in/tactiq-verification.html).

Three things had changed with `v2.1.0-rc14` against `v2.1.0-rc13`. The archive, the procedure and the
script are now listed in `SHA256SUMS`, so they sit inside the Sigstore-signed
set. The archive also carries its own list of files, signed by a further leaf
under the release root whose only extended key usage is the evidence purpose,
so the evidence verifies to the root independently of Sigstore. And the
registration record now carries the revocation lists of the endorsement key
chain that were current when the publisher checked it; the procedure re-checks
them instead of taking the record's word.

We ran `verify-l3.sh` on 2026-12-28 in a clean directory, with the files
downloaded from the release:

```sh
B=https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16
curl -sL $B/SHA256SUMS -o SHA256SUMS
curl -sL $B/verify-l3.sh -o verify-l3.sh
grep ' verify-l3.sh$' SHA256SUMS; sha256sum verify-l3.sh
bash verify-l3.sh --tag v2.1.0-rc16
```

Our output against `v2.1.0-rc16`, observed 2026-12-28: the script is the one listed in `SHA256SUMS`, and the
run ends as below. All one hundred quotes verify under the attestation key named
in the signed record, all one hundred are explained by the slot B values of the
signed reference set and the measurement list of their start, and a record with
one byte changed is rejected. The TPM firmware version carried in every quote is
7.87.19691.2, which the procedure checks against a minimum of 7.87. Infineon's
CA certificates were downloaded from Infineon and their root fingerprint
checked. Step 6b, run by hand on the same day, gives the six expected lines.

```
cbfc2d14698e39b89acb84979a118e915b6c0e2cfbf7af17614d0f54b9a21e52  verify-l3.sh
cbfc2d14698e39b89acb84979a118e915b6c0e2cfbf7af17614d0f54b9a21e52  verify-l3.sh
...
PASS: 340   FAIL: 0   NOT ESTABLISHED: 13
NO CHECK FAILED. Read the NOT ESTABLISHED lines: they are not passes.
```

What this verdict does not cover, taken from the publisher's own procedure. The
attestation key was registered by the publisher on its own bench, and a reader
cannot replay that registration. The challenge was chosen by the publisher's
rule and not by the reader, so it gives an earliest time and nothing more. The
measurement list is shown to be the one the kernel extended; whether each file
named in it belongs to the release is not compared.
A revocation after the registration is not covered. A TPM reset is not by
itself evidence of a reboot. The device log shows the envelopes in it, not that
none are missing. The evidence covers one board. The coverage manifest of
`v2.1.0-rc16` lists the corresponding row as `partial`, for these reasons.

The in-browser check on this site was rebuilt for this release against the
publisher's crate at commit `5ab2cbf`. Before that it knew only quotes whose
PCRs all have a value in the reference set, and it refused every envelope of
`v2.1.0-rc16`. It now takes the evidence bundle and the measurement list of the
start as well. Its level 3 code, run in Node on every quote of the archive by
`scripts/page-l3.mjs`:

```sh
B=https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16
mkdir rel && cd rel
for f in SHA256SUMS rim-rock5a.json rim-rock5a.json.p7s l3-evidence-rc16.tar.gz; do curl -sL $B/$f -o $f; done
curl -sL $B/release-root-r2.pem -o release-root-r2.pem
sha256sum -c --quiet --ignore-missing SHA256SUMS; echo exit=$?
tar -xzf l3-evidence-rc16.tar.gz
cd ..
node scripts/page-l3.mjs . rel rel/l3-evidence-rc16
```

Our output against `v2.1.0-rc16`, observed 2026-12-28: all one hundred quotes
accepted, and the attestation key name the code reports equals `ak_name` in the
signed registration record.

```
exit=0
reference set signature: OK, root public key SHA-256 8ecf5465b921e80e29c91401e6dbc3c60023347ee41bcaac85c8897066c8c27b
result codes over all quotes: {"0":100} (0 = accepted)
attestation key name: 000b35c0941662473b6dc78ce636d83dfcaf1bbdfa68bb69121dd9b3c0b414df0a0a
```

The same code still accepts all forty-four quotes of `v2.1.0-rc15`. The page
itself was opened in Chrome with one quote, `139838095365`: accepted with its
bundle and the list `ima-r0000000713.bin`, refused with the list of another
start, and reported as not checkable without a list. To check a quote of this
release on the page, load its `.bundle` and the `ima-r` file whose number is the
quote's `resetCount`; `VERIFY-L3-rc16.md` has the table. The page does not verify
the registration record; the procedure above does.

Source: <https://github.com/revenue7-eng/tactiq-os/releases/tag/v2.1.0-rc16>

## Release root

Everything the publisher signs under L3 reference set chains to one
certificate, `release-root-r2.pem`. It is attached to the release but is not
listed in `SHA256SUMS`. Inside the signed set it is bound twice:
`rim-rock5a.json` carries the SHA-256 of its public key, and the coverage
manifest carries its fingerprint. That ties the root to the Sigstore signature
of the tag, so a root swapped on the release page after signing is caught. It
does not tie the root to anything outside the publisher's repository: whoever
controls the repository from the start controls both.

The fingerprint, for a reader confirming it through a channel other than the
release page:

```
8E:10:04:1E:BB:FC:CB:A0:36:62:1B:2E:45:36:87:D2:9A:50:D7:15:65:F2:99:CB:41:28:B4:CE:B9:65:FF:E8
```

This page is not that channel. It is hosted under the same GitHub account as
the release, so it adds reach, not independence. The publisher prints the same
value in its measured-boot article on LinkedIn
(<https://www.linkedin.com/pulse/measured-boot-against-what-andrey-lazarev-j3kwc/>),
in an update dated 2026-09-29, and an independent verifier prints the value it observed at
<https://ankr.in/tactiq-verification.html>.

The root and the manifest that names it, directly:

- <https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16/release-root-r2.pem>
- <https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16/rim-rock5a.json>

```sh
B=https://github.com/revenue7-eng/tactiq-os/releases/download/v2.1.0-rc16
curl -sL $B/release-root-r2.pem -o root.pem
openssl x509 -in root.pem -noout -fingerprint -sha256
```

Our output against `v2.1.0-rc16`, observed 2026-12-28:

```
sha256 Fingerprint=8E:10:04:1E:BB:FC:CB:A0:36:62:1B:2E:45:36:87:D2:9A:50:D7:15:65:F2:99:CB:41:28:B4:CE:B9:65:FF:E8
```

## Independent rebuild

`not examined`. This is the next item for this page, and the only one of the
six that no publisher in this catalog has closed.

What exists so far, stated by the publisher and not checked by a third party:

- A procedure from published inputs for the development image, not for the
  release: section 5 of the publisher's
  [`INDEPENDENT_VERIFICATION.md`](https://github.com/revenue7-eng/tactiq-os/blob/main/INDEPENDENT_VERIFICATION.md).
  It names six artefacts with their SHA-256 and the boot measurement reference a
  rebuild has to reproduce.
- A short form for three of the six, the boot loader and the kernel:
  [`rebuild-boot.sh`](https://github.com/revenue7-eng/tactiq-os/blob/main/scripts/rebuild-boot.sh),
  section 5.7 of the same document. It needs Ubuntu 24.04 on x86-64 and no board,
  prints `match` or `DIFFERS` for each file, and leaves a report to send. The
  publisher gives one run of its own: all three matched, under five hours and
  35 GB of disk on a machine with 4 threads and 11 GB of memory.
- The publisher's own passes: the same six artefacts, byte for byte, on three
  hosts
  ([record](https://github.com/revenue7-eng/tactiq-os/blob/main/measurements/independent-verification-20261212.md)).
- For the release image, no such procedure. It is signed with keys that are not
  published, so a rebuild differs from it in the signatures and in everything
  that depends on them.

The publisher rebuilding its own image does not close this item, on this page as
on any other. The verdict changes when a party other than the publisher reports
a rebuild with the sums it got. Reports go to the
[publisher's issue tracker](https://github.com/revenue7-eng/tactiq-os/issues)
and are listed here with their result, whether it matched or not. The publisher
[asked for them in public](https://www.linkedin.com/pulse/fifteen-bytes-andrey-lazarev-yjc6c/)
on 2026-12-28.

| Who | Host | What was rebuilt | Result | Report |
|---|---|---|---|---|
| None so far | | | | |

## Check history

| Revision | Observed | What was checked | Result |
| --- | --- | --- | --- |
| not recorded | 2026-09-11 | Expected measurements | `not yet`, boot chain not closed on this platform |
| `v2.1.0-rc7` | 2026-09-13 | Integrity, signature, SBOM, transparency log, against `v2.1.0-rc7` | All four `published`. Two defects recorded: no release is marked latest, and the certificate is published base64-encoded rather than as PEM |
| source tree, no tag | 2026-09-14 | Both defects, in the publisher's tree | Both addressed in source. The certificate is normalised to PEM from the next tag onwards; the empty `latest` is declared in the publisher's README instead of being undocumented |
| `v2.1.0-rc10` | 2026-09-14 | Integrity, signature, SBOM, transparency log, re-run against `v2.1.0-rc10`, and the page re-keyed to that tag | All four `published`, verdicts unchanged. The certificate defect is confirmed gone: the asset is served as PEM and the decode step is dropped from the commands. The signature asset is still base64, so the two now need different handling and the commands say so. `latest` still redirects to the release list, observed against a second tag. Thirteen artefacts against eleven in `v2.1.0-rc7`, the new ones being an OTA bundle and a verity reference |
| `v2.1.0-rc10` | 2026-09-14 | Expected measurements, against the release only | `not yet` holds. The publisher now issues a verity root hash for the artefact, which is not a boot measurement for the platform. The hardware state behind the 2026-09-11 verdict was not re-examined |
| `v2.1.0-rc11` | 2026-09-22 | Integrity, signature, SBOM, transparency log, re-run against `v2.1.0-rc11`, and the page re-keyed to that tag | All four `published`, verdicts unchanged. Twenty artefacts against thirteen in `v2.1.0-rc10`. `latest` still redirects to the release list, observed against a third tag |
| `v2.1.0-rc11` | 2026-09-22 | Expected measurements, against the release only | `published`. The release carries `pcr-reference-rock5a.json` with the five inputs and the program that derive it; recomputed from the downloaded files, byte-identical to the published reference |
| `v2.1.0-rc11` | 2026-09-22 | L3 reference set | `not yet`. The reference set is published and signed, but no device produces a signed attestation envelope to check against it |
| `v2.1.0-rc13` | 2026-09-28 | Integrity, signature, SBOM, transparency log, expected measurements, re-run against `v2.1.0-rc13`, and the page re-keyed to that tag | All five `published`, verdicts unchanged. Twenty-three artefacts against twenty in `v2.1.0-rc11`, the new ones being the signed reference integrity manifest with its signature and a release identification file. The reference recomputed from the downloaded inputs is byte-identical to the published one. `latest` still redirects to the release list, observed against a fourth tag |
| `v2.1.0-rc13` | 2026-09-28 | L3 reference set, against `v2.1.0-rc13` | `published`. The publisher's procedure `VERIFY-L3-rc13.md` run in a clean directory from the release assets and `l3-evidence-rc13.tar.gz`: every check passed, a tampered record was rejected. Infineon's server was unreachable from our network, so the archive copies of its CA certificates were used, pinned by fingerprint. The in-browser check was not run |
| `v2.1.0-rc13` | 2026-09-28 | In-browser L3 check, against `v2.1.0-rc13` | The check was rebuilt against the publisher's crate at `8893034` and now reads envelope v2 (quote, attestation key public area); envelope v1 is refused. Both quotes in `l3-evidence-rc13.tar.gz` accepted under the pinned release root; the reported attestation key name equals `ak_name` in the signed record. Verdict unchanged |
| not recorded | 2026-09-29 | Release root | Not listed in `SHA256SUMS`; bound inside the signed set through `rim-rock5a.json` and the coverage manifest. Fingerprint added to this page, with the note that this page shares the release's GitHub account and is not a second channel |
| `v2.1.0-rc14` | 2026-10-13 | Integrity, signature, SBOM, transparency log, expected measurements, re-run against `v2.1.0-rc14`, and the page re-keyed to that tag | All five `published`, verdicts unchanged. Twenty-eight artefacts against twenty-three in `v2.1.0-rc13`, the new ones being the L3 evidence archive with its procedure and script, a bootloader CVE report and a layer set check. The reference models the new bootloader path and is recomputed with fewer inputs; the recomputation is byte-identical to the published one. `latest` still redirects to the release list, observed against a fifth tag |
| `v2.1.0-rc14` | 2026-10-13 | L3 reference set, against `v2.1.0-rc14` | `published`, verdict unchanged. `verify-l3-rc14.sh` run from the release files: 91 checks passed, none failed, 12 not established. Nineteen quotes, all matching slot B. The evidence is now inside `SHA256SUMS` and its own list is signed under the release root. Infineon's server was unreachable from our network, so the archive copies of its CA certificates were used, pinned by fingerprint |
| `v2.1.0-rc14` | 2026-10-13 | In-browser L3 check, against `v2.1.0-rc14` | First quote of the archive accepted under the pinned release root; the reported attestation key name equals `ak_name` in the signed record. The other quotes were not run through the page |
| `v2.1.0-rc14` | 2026-10-13 | Release root | Fingerprint re-read from the `v2.1.0-rc14` release assets, unchanged |
| `v2.1.0-rc15` | 2026-12-04 | Integrity, signature, SBOM, transparency log, expected measurements, re-run against `v2.1.0-rc15`, and the page re-keyed to that tag | All five `published`, verdicts unchanged. Twenty-eight artefacts, as in `v2.1.0-rc14`: four renamed with the tag, and `verify-l3-rc14.sh` replaced by the tag-independent `verify-l3.sh`. The reference recomputed from the downloaded inputs is byte-identical to the published one. The `latest` redirect could not be requested from our network and was not re-observed |
| `v2.1.0-rc15` | 2026-12-04 | L3 reference set, against `v2.1.0-rc15` | `published`, verdict unchanged. `verify-l3.sh --tag v2.1.0-rc15` run from the release files: 170 checks passed, none failed, 11 not established. Forty-four quotes from two cold starts, all matching slot A; with `v2.1.0-rc14` the observed slot was B. A tampered record was rejected. Infineon's CA certificates were downloaded from Infineon this time. The script's default tag is `v2.1.0-rc14`, so the tag has to be given |
| `v2.1.0-rc15` | 2026-12-04 | Release root | Fingerprint re-read from the `v2.1.0-rc15` release assets, unchanged |
| `v2.1.0-rc15` | 2026-12-04 | Level 3 code of the page, against `v2.1.0-rc15` | Run in Node by `scripts/page-l3.mjs` on all forty-four quotes: all accepted under the pinned release root; the reported attestation key name equals `ak_name` in the signed record. The page was not opened in a browser |
| `v2.1.0-rc16` | 2026-12-28 | Integrity, signature, SBOM, transparency log, expected measurements, re-run against `v2.1.0-rc16`, and the page re-keyed to that tag | All five `published`, verdicts unchanged. Twenty-eight artefacts, as in `v2.1.0-rc15`, four renamed with the tag. The reference recomputed from the downloaded inputs is byte-identical to the published one. The `latest` redirect could not be requested from our network and was not re-observed |
| `v2.1.0-rc16` | 2026-12-28 | L3 reference set, against `v2.1.0-rc16` | `published`, verdict unchanged. `verify-l3.sh --tag v2.1.0-rc16` run from the release files: 340 checks passed, none failed, 13 not established. One hundred quotes over PCR 0 to 12 from six cold starts, all slot B; PCR 10 to 12 replayed from the measurement list of each start. The challenge checked by step 6b of the procedure. A tampered record was rejected |
| `v2.1.0-rc16` | 2026-12-28 | In-browser L3 check, against `v2.1.0-rc16` | As it stood, the check refused all one hundred envelopes: it could not appraise a quote that covers PCRs without a reference value. Rebuilt against the publisher's crate at `5ab2cbf` with a replay of the measurement list; all one hundred accepted in Node, and one in Chrome. All forty-four quotes of `v2.1.0-rc15` still accepted |
| `v2.1.0-rc16` | 2026-12-28 | Release root | Fingerprint re-read from the `v2.1.0-rc16` release assets, unchanged |
| source tree, no tag | 2026-12-28 | Independent rebuild | `not examined`, unchanged. The page now says what the publisher offers for a rebuild and what would change the verdict |
| `v2.1.0-rc16` | 2026-12-28 | L3 reference set and in-browser check: a quote that leaves out the PCRs the reference set names as logged | `published`, verdict unchanged. The released script accepts such a quote, and so did the in-browser check. Reported by Capt Anil Sharma. The in-browser check now refuses it; all one hundred quotes of `v2.1.0-rc16` are still accepted |
| source tree, no tag | 2026-12-28 | Independent rebuild: a short form and a table for reports | `not examined`, unchanged. The publisher added a script for the boot loader and the kernel and asked readers for rebuilds. No report from outside yet |
