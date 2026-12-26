# Architecture Decisions 

this doc records significant technical decisions made during the dev of russy.

## ADR 001: rust are primary language

status: accepted 
rust provied mem safety, native performance & cross platform support.

## ADR 002: matrix as the comms protocol

status: accepted
matrix provides open federated comms protocoal & interoperability with existing clients.

## ADR 003: official matrix rust dDK

status: accepted
russy will use the official Matrix Rust SDK
instead of independently implementing the protocol.

## ADR 004: cargo workspace architecture

status: accepted
application logic protocol integration &
the desktop application are separated into
independent workspace packages.

## ADR 005: desktop first development

status: accepted
init development targets desktop platforms.
mobile & web clients may be considered after
the application core becomes sufficiently mature.
