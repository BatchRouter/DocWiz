## Install {#install}

BuildWiz supplies GitHub Actions workflows and packaging scripts for maintainers. To inspect them offline, download the [workflow ZIP](https://github.com/BatchRouter/BuildWiz/releases/download/v1.8.2/BuildWiz-1.8.2.zip) and [SHA-256 manifest](https://github.com/BatchRouter/BuildWiz/releases/download/v1.8.2/SHA256SUMS) for the same version. Compare the full checksum before extracting it.

```powershell
Get-FileHash -Algorithm SHA256 .\BuildWiz-1.8.2.zip
```

On Linux use `sha256sum ./BuildWiz-1.8.2.zip`. On macOS use `shasum -a 256 ./BuildWiz-1.8.2.zip`.

## Quick start {#quick-start}

Open [BuildWiz at v1.8.2](https://github.com/BatchRouter/BuildWiz/tree/v1.8.2) and review the reusable app workflow and helper scripts. In a separate app checkout, inspect `packaging/app.toml` and `.github/workflows/build.yml`. The app ID, processor targets and package names must match the release plan. Keep an existing Windows upgrade ID unchanged across updates.

## Recipes {#recipes}

### Verify a workflow pin {#workflow-pin}

In a verified BuildWiz checkout, resolve the selected tag to its full commit.

```sh
git rev-parse 'v1.8.2^{commit}'
```

Compare that result to the revision after `@` in the app’s reusable workflow reference. Check the website workflow separately. Use the [versioned application setup guide](https://github.com/BatchRouter/BuildWiz/blob/v1.8.2/README.md#add-an-app) when adding a project.

### Check the packages before publishing {#release-check}

1. Confirm the application version, installer and archive names, upgrade IDs and release channel. Review the package plan for exclusions.
2. Open a pull request and inspect the checks for each platform. For a reused artifact, compare the recorded source tree to the reviewed candidate. A workflow dispatch can request a fresh build.
3. After the tested tree reaches the release branch, an authorized maintainer can tag that commit. Check the public files and SHA-256 list. Verify the setup package with [ExeWiz](../exewiz/#install).
4. Confirm the web directory and [StoreWiz](../storewiz/#quick-start) display the intended release and channel. Update the [DocWiz manual](../docwiz/#update-guide) and the project’s release notes.

## Reference {#reference}

[BuildWiz 1.8.2 changes](https://github.com/BatchRouter/BuildWiz/blob/v1.8.2/docs/releases/1.8.2.md) · [Build, test and package workflow](https://github.com/BatchRouter/BuildWiz/blob/v1.8.2/.github/workflows/app.yml) · [Developer workspace](../corewiz/#quick-start)

## Troubleshooting {#troubleshooting}

- **No new build on a branch push.** Check the app’s pull request, tag and manual dispatch triggers. A branch push by itself can leave the build waiting for review.
- **Missing format.** Check the app's supported platforms, declared exclusions and custom packaging jobs.
- **Wrong download version.** Compare the workflow revision, published tag, checksums and catalog entry. A release upload and a site deployment can finish at different times.
