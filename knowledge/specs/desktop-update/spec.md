# desktop-update Specification

## Purpose

How the desktop app on a Mac learns that a newer Factkeep is out, verifies and installs it, and restarts into it while the person's spaces, agents and settings stay as they are.

## Requirements

### Requirement: The app offers a newer release
The desktop app SHALL ask the public release feed shortly after the window opens, at most once a day, and when **Check for Updates…** is chosen. A newer version SHALL be offered in a native dialog with its notes and **Update** and **Later**; nothing installs without **Update**. A manual check with nothing newer SHALL say this is the newest version; a failed automatic check stays quiet and a failed manual check says why.

#### Scenario: A newer release is offered
- **GIVEN** the app is version 0.5.0 and the feed offers 0.5.1
- **WHEN** the app checks, by itself or through **Check for Updates…**
- **THEN** a native dialog names 0.5.1 and its notes with **Update** and **Later**, and no page changes

#### Scenario: Later
- **GIVEN** the dialog for 0.5.1 is shown
- **WHEN** the person chooses **Later**
- **THEN** nothing is downloaded or installed, and the app does not ask again until its next start or the next day

#### Scenario: Nothing newer
- **GIVEN** the app is version 0.5.0 and the feed offers 0.5.0 or 0.4.9
- **WHEN** the person chooses **Check for Updates…**
- **THEN** it says that 0.5.0 is the newest version, and no update is offered or installed

#### Scenario: The feed cannot be reached
- **GIVEN** the feed cannot be reached
- **WHEN** an automatic check runs
- **THEN** nothing is shown and the app goes on
- **WHEN** the person chooses **Check for Updates…**
- **THEN** a native alert says that the update feed could not be reached and why, and nothing is installed

#### Scenario: One check at a time
- **GIVEN** a check or a download is already running
- **WHEN** the person asks again
- **THEN** the app says that it is already checking or downloading, and no second download starts

### Requirement: Only a verified release for this Mac is installed
The shell SHALL install an update only when the manifest is signed with the Factkeep update key, the download for this Mac's processor (aarch64 or x86_64) is present at a release address of this repository over HTTPS, the archive's size and SHA-256 match the manifest, the unpacked `Factkeep.app` carries the manifest's version, and its code signature verifies. Any failure MUST leave the running app and all its data as they were and say why.

#### Scenario: A verified release
- **GIVEN** a signed manifest for 0.5.1 with this Mac's zip, and an archive whose size and SHA-256 match
- **WHEN** the person chooses **Update**
- **THEN** the zip is downloaded and unpacked, the app inside has version 0.5.1 and a valid code signature, and the bundle at the running app's path is replaced by it, with the old bundle kept

#### Scenario: A tampered archive
- **GIVEN** the archive's bytes changed after the manifest was signed
- **WHEN** the update is checked
- **THEN** the SHA-256 does not match, the update is refused, the running app and its data are untouched, and a native alert says why

#### Scenario: A manifest not signed by Factkeep
- **GIVEN** a manifest made or changed without the update key, or without its signature
- **WHEN** the update is checked
- **THEN** the signature does not verify, the update is refused, the running app is untouched, and an alert says why

#### Scenario: No download for this Mac
- **GIVEN** a signed manifest with only the other processor's zip
- **WHEN** the update is checked
- **THEN** it is refused and the alert names this Mac's processor

#### Scenario: An address that is not a Factkeep release over HTTPS
- **GIVEN** a signed manifest that names a download at another host or over HTTP
- **WHEN** the update is checked
- **THEN** it is refused and the running app is untouched

#### Scenario: An app that is not the one the manifest names
- **GIVEN** a zip whose `Factkeep.app` has another version, no valid code signature, or no `factkeep` program
- **WHEN** the update is checked
- **THEN** it is refused, the running app is untouched, and the alert says why

#### Scenario: The bundle cannot be written
- **GIVEN** the app runs from a place where its bundle cannot be replaced, such as a read-only folder
- **WHEN** the person chooses **Update**
- **THEN** the update is refused before any change, and the alert says where the app must be for the update to work

#### Scenario: A download or network failure
- **GIVEN** the network fails or the download stops
- **WHEN** the update is being downloaded
- **THEN** the running app and its data are untouched, and the person is told why the update did not happen

### Requirement: The restart keeps the person's work
An installed update SHALL replace the bundle at the path of the running app and start the new version, keeping the app's data folder, spaces, pages, agents, runners and settings as they were. The old bundle SHALL be kept until the new version starts. If an agent is at work, **Restart Now** SHALL ask first as Quit does; a no keeps the app running on the old version. **Later** after the install SHALL keep the app running and the next start SHALL open the new version.

#### Scenario: Restart into the new version
- **GIVEN** the 0.5.1 update is installed and the app offers **Restart Now** and **Later**
- **WHEN** the person chooses **Restart Now** and no agent is at work
- **THEN** the server stops cleanly, the new app opens and reports version 0.5.1, and the spaces, pages, agents and settings are as they were

#### Scenario: An agent is at work
- **GIVEN** an agent holds a task and the 0.5.1 update is installed
- **WHEN** the person chooses **Restart Now**
- **THEN** the app asks first, naming the work; a no leaves 0.5.0 running, gives up no task and keeps 0.5.1 for the next start; a yes stops the server as Quit does and opens 0.5.1

#### Scenario: Later after the install
- **GIVEN** a verified update is installed and the app offers **Restart Now** and **Later**
- **WHEN** the person chooses **Later**
- **THEN** the app keeps running the old version, and the next start opens the new one without downloading it again

#### Scenario: A failure while replacing the bundle
- **GIVEN** the new bundle cannot be moved into the app's path
- **WHEN** the swap fails
- **THEN** the old bundle stays where it was, the app still opens, the data is untouched, and an alert says why

#### Scenario: The old bundle after the new one starts
- **GIVEN** 0.5.1 has started from the replaced bundle
- **WHEN** its start completes
- **THEN** the kept copy of 0.5.0 is removed, and no update file is left in the app's data folder

### Requirement: A release carries signed update materials
The release workflow SHALL write `latest.json` with the version, date, notes and, for each Mac processor, the zip's release address, size and SHA-256; sign its exact bytes into `latest.json.sig` with the Factkeep update key; and attach both to the draft release beside the zips and `SHA256SUMS`. It MUST fail before creating a draft when the signing key is missing. The app's public key SHALL be committed in the repository, and the private key MUST NOT be in it.

#### Scenario: A draft release
- **GIVEN** a tag and the signing key secret
- **WHEN** the release workflow finishes
- **THEN** the draft carries the two desktop zips, `SHA256SUMS`, `latest.json` and `latest.json.sig`, and the manifest verifies with the public key in the app

#### Scenario: The signing key is missing
- **GIVEN** no signing key secret
- **WHEN** the release workflow runs
- **THEN** it stops before creating a draft and says which secret is missing

#### Scenario: A manifest made by hand
- **WHEN** `cargo xtask release-manifest` writes a manifest for two invented zips
- **THEN** it contains both processors' addresses, sizes and SHA-256 values, and its signature verifies with the committed public key

#### Scenario: Manual download still works
- **WHEN** a person downloads a zip from the release by hand
- **THEN** the zip and `SHA256SUMS` are the same files as before this change, and the manifest is only added beside them

### Requirement: Only the shell updates, and only on macOS
The updater SHALL run only in the desktop shell, reached from its menu and its own dialogs. No page of a server may trigger, read or watch an update through the shell, and no Tauri capability or page command SHALL be added for it. The desktop app checks for updates only on macOS, and says on another system that the app updates on macOS only.

#### Scenario: A page cannot update
- **WHEN** a page of the server is loaded in the app window
- **THEN** it has no call that checks, downloads or installs an update, and `cargo xtask check` finds no command or right for a page

#### Scenario: A build that is not a packed app
- **GIVEN** the shell runs from a build folder and not from `Factkeep.app`
- **WHEN** a person chooses **Check for Updates…**
- **THEN** it says that only the packed app updates itself, and nothing is changed
