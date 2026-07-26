### FrAPI — Free API client/server tester.

![General_01](./assets/screens/general_01.png)

## Description

This application is built purely in Rust, aimed mainly at making fast API requests.
At the same time it's an alternative to `Postman` — more lightweight, with no telemetry, though with fewer features.
It's an excellent fit when you need to test something quickly, here and now, with limited resources.
The application is also planned to work as a mock API server for testing, with a constructor for complex data models and some basic operations on data.

### !! This application is under heavy development !!

> _Note: parts of this project were created with the help of AI._

Pros:

- lightweight
- easy to deploy — just a single file
- no telemetry, accounts, clouds, etc.
- fast
- can be built on any OS where the Rust libraries it uses are available (macOS, Windows, Linux, etc.)

Cons:

- fewer features than `Postman`
- no shared data for teams
- the UI is still a little clumsy
- a limited set of protocols

### Build

For a quick local build, install `Rust 1.94` (if you haven't already), then run from the project directory:

`cargo build --release`

Per-platform packaging — the macOS `.app`, the Windows `.exe` with embedded icon and metadata, and the Linux binary, each zipped under `dist/<version>/` — is handled by the scripts in [`scripts/`](./scripts/README.md). See that README for the per-platform prerequisites and usage.

### Roadmap:

1. ~~Create a working build with basic client-request abilities~~ - Done
2. ~~Add authentication — `Basic` and `Bearer`~~
3. ~~Add self-hosted servers with model builders for mocking HTTP data~~
4. ~~Add self-hosted servers with model builders for mocking WS data~~
5. ~~Add environment variables~~
6. Add the `MQTT` protocol for requests
7. ~~Create a `Settings` page with some basic settings~~
8. ~~Add custom method input~~
9. ~~Add default request headers~~
10. ~~Add a dropdown of standard request-header values~~
11. ~~Send a request on Enter~~
12. ~~Auto-prepend `https` to a request URL when no `http`/`https` scheme is present~~
13. ~~Add a context menu (duplicate, delete) for requests, servers, response data and env containers~~
14. ~~Generalize all list-item entities to use the same widget everywhere~~
15. ~~Generalize the table-like widget for use everywhere~~

### Bugs:

1. ~~Response-list widget ID error on the Headers page when unfolded~~
2. ~~Responses-list page — buttons need margin; the 2nd row should have more space at the bottom~~
3. ~~Menu button errors when changing pages~~
4. ~~Dropdown menu for env suggestions is too narrow — forces text onto multiple lines~~
5. ~~Up and down keys don't work for suggestions~~
6. ~~Request URL field caret has a minimal size before any text is entered~~
7. ~~Saving from the exit dialog didn't actually save~~
