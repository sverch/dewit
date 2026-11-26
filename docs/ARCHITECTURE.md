# Architecture

The general flow of deployment in Dewit is:

```txt
Your App -> Dewit Client -> Dewit Core -> Dewit Provider -> External Provider
```

## Clients

Client libraries for interacting with Dewit.

## Client API

The interface between the client libraries and the core. See
[the Client API](CLIENT-API.md).

## Core

The main execution engine that handles dependencies, deployment, and state
tracking.

## Provider API

The interface between the core and specific providers.

## Providers

Code for interfacing directly with external providers.

## Modules

A system for defining custom resources.
