# WinGet release updates

The [WinGet workflow](https://github.com/VergeCursor/Verge/actions/workflows/winget.yml) runs when a release is published, including previews tagged like `v0.1.5`. Upload `VergeCursor-Setup.msi` and `SHA256SUMS.txt` before publishing. Only the per-user x64 MSI is packaged.

The workflow checks the release digests, MSI identity and installer checksum, updates the three manifests from the latest accepted version of `Jisakai.VergeCursor`, then validates them against Microsoft's schemas. Already published versions and existing submissions are skipped. A changed installer layout or schema requires review.

## Submission

The default Actions token cannot open pull requests in Microsoft's repository. Without a publishing credential, the workflow saves a manifest artifact and warns that submission was skipped.

To enable automatic submissions, keep the `Jisakai/winget-pkgs` fork and add a dedicated expiring GitHub classic token owned by Jisakai with only the `public_repo` scope as the Actions secret `WINGET_TOKEN`. This scope allows writes across accessible public repositories. Never reuse a general CLI token. Rotate the secret before it expires.

For a previous release, missing assets at publish time, or a release published using Actions' default token, use **Run workflow** on **main**, enter the tag and leave submission unchecked for a dry run. Check submission to open the PR. Microsoft reviews each update. The version becomes available after merge and indexing.

To prepare and verify locally with PowerShell 7 and WinGet, run `./scripts/winget.ps1 -Tag v0.1.5` from the repository root. The MSI is inspected without running it. Output goes to `target/winget/<version>`.
