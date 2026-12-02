# Sharing with a partner

Finance shares through one folder on your NAS that you both can reach over SMB. Only transactions you marked as shared are ever written there. Personal ones stay on your computer.

## Setup

1. In Finder, connect to the NAS once (Go, Connect to Server, `smb://<nas>/<share>`) and tick "Remember this password in my keychain". Use a VPN such as Tailscale when you are away from home.
2. In **Settings, Sharing**, click **Choose** and pick the folder on the share. It looks like `/Volumes/<share>/<folder>`. The folder must already exist. The app never creates it.
3. Enter the **NAS address** (its host name or IP, for example `nas.local`).
4. Enter your name in Settings, so your shared transactions are labelled.

## Reconnecting automatically

With the NAS address set, the app mounts the share itself whenever the folder is missing, for example after a restart. You do not need to open Finder first.

- The address of the share is worked out from the folder you chose (`/Volumes/<share>/...`) and the NAS address.
- macOS asks for the password only if it is not in your Keychain yet. The app never sees or stores it.
- The app also checks that the folder is really on the network share. A leftover empty mount point on your Mac's disk is not accepted, so shared files are never written to the wrong place.
- If the NAS cannot be reached (VPN off), the sidebar shows "Sync failed". Click it to try again.

Without a NAS address, the app only uses the folder if it is already mounted.

## What is written

| File | Content |
| --- | --- |
| `transactions-<name>.csv` | Your shared transactions, in the export format. Only you write this file. |
| `shared.csv` | All people's shared transactions merged. |

Files are replaced through a temporary file, so a reader never sees half a file.

## When it syncs

At startup, two seconds after any change, every minute while the app is open, and on demand: click the sync status at the bottom of the sidebar, or **Sync now** in Settings. The every-minute sync never mounts the share: if the NAS was disconnected, it reports a failure until you sync on demand or change something.

## The shared overview

Once sharing is set up, the Overview has a **Personal / Shared** switch. Shared shows combined shared spending per month with the same charts as the Overview (category donuts and the income / expenses bars), who paid what, and with exactly two people the amount one owes the other for an equal split. Personal is your own month, including what you shared. There is no separate Shared tab and no transaction list in the shared overview: click a category to see its transactions.

## Seeing what others shared in Transactions

When sharing is set up, the Transactions screen has an **Only mine / With shared by others** switch. With the second option the list also contains the transactions other people marked as shared, read from the shared folder, with a **Who** column naming whose each one is (your own rows show your name). They are read-only, follow every filter (month, category, type, search), count towards the totals and are included in exports. The filter *Personal* hides them, and so does viewing a single upload. Clicking a category in the shared overview opens Transactions with this switch on. If the folder can't be read (for example the NAS is off), you still get your own transactions with a note saying why.
