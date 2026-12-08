# Lint-Swift

A composite action for linting Swift code with SwiftFormat and SwiftLint on a
Linux x86-64 runner. It installs both tools at pinned versions, checks each
download against its SHA-256 checksum, and runs `swiftformat --lint` and
`swiftlint lint --strict` in the working directory. The `.swiftformat` and
`.swiftlint.yml` files there set the rules.

SwiftLint loads SourceKit from the runner's Swift toolchain. GitHub's Ubuntu
runner images include one.

## Usage

```yaml
name: Lint

on: pull_request

permissions:
  contents: read

jobs:
  swift:
    name: Swift
    runs-on: ubuntu-26.04
    steps:
      - name: Checkout
        uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1

      - name: Lint Swift Code
        uses: ./.github/actions/lint-swift
        with:
          working-directory: shells/macos
```

## Inputs

| Input                 | Required | Default                                                            | Description                                                                           |
| --------------------- | -------- | ------------------------------------------------------------------ | ------------------------------------------------------------------------------------- |
| `working-directory`   | No       | `.`                                                                | The directory that holds the Swift code, `.swiftformat`, and `.swiftlint.yml`.        |
| `swiftformat-version` | No       | `0.64.7`                                                           | The SwiftFormat release to install.                                                   |
| `swiftformat-sha256`  | No       | `819aea026e1c630f46b234ed84481e56d9eb3cfe7024cd51b1af55169c8e13bb` | The SHA-256 checksum of the `swiftformat_linux.zip` asset of `swiftformat-version`.   |
| `swiftlint-version`   | No       | `0.65.1`                                                           | The SwiftLint release to install.                                                     |
| `swiftlint-sha256`    | No       | `caeed6f4a679c35539ffaf124f6c4ab4a8416917f7d8796279dc52b74026059d` | The SHA-256 checksum of the `swiftlint_linux_amd64.zip` asset of `swiftlint-version`. |

## Outputs

The action doesn't set any outputs.
