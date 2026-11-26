<p align="center">
  <a href="#readme">
    <img
      alt="RESTKnot logo"
      src="docs/img/resknot-banner.svg"
      height="150"
      width="500"
    >
  </a>
</p>

<p align="center">
  <a href="https://github.com/BiznetGIO/RESTKnot/actions/workflows/ci_api.yml"><img alt="Build status" src="https://github.com/BiznetGIO/RESTKnot/actions/workflows/ci_api.yml/badge.svg"></a>
</p>

Manage DNS records with asynchronous and simple APIs.

RESTKnot provide a high-level asynchronous API to existing Knot DNS server. This project consists of
three applications: RESTKnot agent, RESTKnot API, and RESTKnot CLI. A user can
create DNS record through web API provided by RESTKnot API, or as command line
app using RESTKnot CLI. Both of them send command to RESTKnot agent which will
be translated into Knot DNS action.

## Features

- Asynchronous operation
- Created default DNS records when adding new zone.
- Untangle all related record when deleting zone with single API.
- Prevent wrong RDATA format with validation support.
- Prevent record lost by checking RDATA contents before adding any record.

## Project information

- [Documentation](docs/README.md)
- [Contributing](docs/project/contributing.md)
- [Changelog](CHANGELOG.md)
- [License](LICENSE)
