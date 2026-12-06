# KNX on SnapDog OS

SnapDog has two exclusive KNX configuration modes. In client mode, the TOML
configuration supplies group addresses and SnapDog connects to a KNX gateway.
In device mode, ETS supplies the group-address bindings and application
parameters. Remove all TOML group addresses before switching to device mode;
existing mixed configurations are rejected on startup and require correction.
The legacy `[knx] mode` spelling is recognized as the role and is written back
as `role`. If both are present, resolve the duplicate in the advanced TOML
editor before using the structured editor.
Even an empty TOML group-address entry counts as present; the UI identifies it
and provides an explicit removal action.
Switching modes in the UI does not discard an existing gateway URL. Device mode
cannot be saved until the user explicitly removes it or returns to client mode.

In device mode, the optional KNX multicast interface accepts a local IPv4
address or interface name. It selects the multicast interface; it does not
restrict the KNXnet/IP listener. UDP port 3671 listens on all interfaces, so
use a firewall where network access must be limited.

The Control UI can display live device state and toggle programming mode when a
compatible server is running. The live programmed flag is not a guarantee that
the latest state has been persisted to disk.

In device mode the normal configuration forms edit the bootstrap TOML, not the
ETS download. The loaded-configuration panel reads a restricted, non-secret
summary from the running server (including its effective HTTP port, audio format,
zones, clients and radio names). It reflects the configuration loaded at server
start, including whether the active application settings came from ETS or the
bootstrap, not necessarily a download still in progress; it is unavailable when the
server or local control socket is unavailable. Credentials and URLs are omitted.

ETS product version 15 adds an MQTT username field. Program it along with the
password; an empty username with a non-empty password makes MQTT invalid and
disables the integration. A non-empty `SNAPDOG_MQTT_USERNAME` environment
variable still overrides the ETS value. The server retains compatibility with
version 14 programming, which has no username field: if it contains a password
but no environment username, the password is ignored and MQTT may connect
without authentication. This legacy case is logged and shown in the UI. Import
the new product database and program a username, or configure the environment
override. Keep a backup before downloading the newer product: firmware that only
supports version 14 cannot read a version 15 application download.

## ETS state and updates

SnapDog OS configures a dedicated `/data/snapdog/knx-state` directory for ETS
memory. It is root-owned, belongs to the `snapdog-knx` group, and has mode
`2770`; the state file has mode `0640`. Only the server and controller should
belong to this group. This allows successive dynamic server identities and the
controller's configuration guard to read the same state without exposing ETS
credentials to other users. Initialization and server startup fail closed if
these permissions are unsafe.

The image build checks for KNX OS contract 4 in the packaged server binary,
and the service checks the contract again at startup. The currently pinned
SnapDog 0.37.2 predates this contract, so an image build must fail until a
released server containing it is pinned. The binary marker is a compatibility
check, not a substitute for artifact integrity verification or functional tests.

If an older ETS memory file exists in the server's working directory or the
ordinary `[system].state_dir`, startup stops with its path and migration advice.
Stop the server, back up all copies, resolve any conflicting files, and move the
chosen file to `/data/snapdog/knx-state/knx-memory.bin` with group `snapdog-knx`
and mode `0640` before restarting. Never overwrite another copy blindly.

The dedicated directory does not modify the legacy state directory on a trial
boot. A rollback to an older server is not guaranteed to use ETS state written
by the newer server: older binaries can use a different path or memory format.
Keep the backup until both the update and any required rollback have been
verified. Physical device and update/rollback qualification remains necessary.

## Controller/server integration test

Build the matching SnapDog server and run the ignored controller test with
`SNAPDOG_KNX_TEST_SERVER` set to the absolute path of that executable:

```sh
cargo test --manifest-path snapdog-ctrl/Cargo.toml --locked \
  controller_talks_to_real_snapdog_process -- --ignored --test-threads=1
```

Run it in an isolated environment: the real KNX server binds UDP port 3671 on
all interfaces, and AirPlay may also bind outside loopback. The test verifies
the actual local status and programming-mode exchange; it does not replace ETS,
hardware, or A/B-update testing.

For Linux systemd qualification, build a compatible Linux server binary and run
`sudo python3 scripts/qa/knx_systemd.py /absolute/path/to/snapdog` in a disposable
VM. The test starts two distinct dynamic users in private network namespaces,
simulates a KNX individual-address write, checks persistence across the restart,
and checks access with restricted controller capabilities and an untrusted user.
It uses the VM's `adm` group for the test only and removes its temporary files and
services. It does not test a full ETS application download or an OS A/B update.
