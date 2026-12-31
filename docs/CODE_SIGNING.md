# Code signing policy

Releases are **not signed yet**. We plan to apply to [SignPath Foundation](https://signpath.org/) for free code signing. This page describes how signing will work once the project is accepted.

> Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by [SignPath Foundation](https://signpath.org/)

## Team roles

- Committers and reviewers: [gothlaid](https://github.com/gothlaid), [rahatkenzhebekov](https://github.com/rahatkenzhebekov)
- Approver: [gothlaid](https://github.com/gothlaid)

Changes from anyone else are reviewed by a committer before they are merged. The approver confirms every signing request by hand.

## What is signed

- Only files built from the source code in this repository by [GitHub Actions](../.github/workflows/installer.yml): the epiCRust program, its installer and its uninstaller.
- The installer also contains [legendary](https://github.com/legendary-gl/legendary), a separate open source program. We include its official release, checked against a fixed SHA-256 sum, and do not sign it with our certificate.

## Privacy

See the [privacy policy](PRIVACY.md).

## Reporting a problem

If a signed file looks wrong or suspicious, please [open an issue](https://github.com/gothlaid/epiCRust/issues).
