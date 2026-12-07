# Dewit

Dewit is an Infrastructure as Data tool with the following principles:

- Declarative Infrastructure
- No Client Side Logic

See [this blog
post](https://shaunverch.com/iac/terraform/2026/11/26/terraform-can-only-be-tested-end-to-end.html)
to get a sense of the motivation behind this.

## History

This is the third iteration of an idea I've been working on for a while,
re-built from scratch from November 26th to December 7th, 2026. Since I'm
trying to carefully analyze each line, it's not fully completed yet.

You can see some of the ideas that inspired it, from this project I started in
July 2018: [butter](https://github.com/sverch/butter). It later became
[Cloudless](https://github.com/getcloudless/cloudless) as I worked on it more.

Ultimately, this is a mapping issue. How do you map a user's intention to the
underlying provider. I realized that approach encoded the mapping in python,
and that was not a scalable solution.

This takes a different approach, by modeling each resource directly as data,
it means that we can use pure function mappers to abstract those resources.

## Status

See [docs/ARCHITECTURE.md](/docs/ARCHITECTURE.md). Currently only the provider
interface, provider management, and [Client API](/docs/CLIENT-API.md) are
done. Things not yet done:

- Execution planner: builds execution graph from new and current resources.
- Client library: native types for current providers.
- Module system: pure function mapping interface.
