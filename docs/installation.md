# Installation and maintenance

## Requirements

- macOS
- Node.js 22.12 or newer (`.nvmrc` pins a version)
- Rust 1.85 or newer
- Xcode command line tools

## Install or update

```sh
./scripts/install.sh            # build and install to /Applications/Finance.app
./scripts/install.sh --open     # ...and launch it
./scripts/install.sh --help     # all options
```

Re-running the script updates an existing installation. Data in `~/.finance` is never touched by an update.

## Maintenance

Maintenance is done from the command line only:

```sh
./scripts/install.sh --update      # pull the latest code and reinstall
./scripts/install.sh --reset       # delete local data in ~/.finance (asks first)
./scripts/uninstall.sh             # remove the app AND all data in ~/.finance (asks first)
```

## Data location

Everything lives in `~/.finance`. Set `FINANCE_HOME` to use another folder, for example for a second profile.
