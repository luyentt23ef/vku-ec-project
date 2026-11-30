# ClubTicket – Blockchain-Based Event Ticket Management System

## Project Title

**ClubTicket – Blockchain-Based Event Ticket Management System**

## Project Description

ClubTicket is a decentralized event ticket management system built on the Stellar blockchain using Soroban smart contracts. The project is designed to help student clubs and event organizers manage event registration, ticket issuance, and attendee check-in transparently and securely.

The smart contract allows organizers to create events with a predefined maximum ticket supply. Students can register for events using their Stellar wallet addresses, while organizers can verify attendance through the check-in function.

All event and ticket information is stored in the smart contract's persistent storage, allowing users to check ticket availability and registration status directly on the blockchain.

## Project Vision

The vision of ClubTicket is to provide a simple, transparent, and reliable blockchain-based solution for managing student events.

By using Stellar and Soroban smart contracts, ClubTicket aims to reduce manual ticket management, prevent duplicate registrations and ticket overselling, and ensure that only authorized event organizers can confirm attendee check-ins.

The project also serves as a practical application of blockchain technology in university activities and event management.

## Key Features

- **Event Creation:** Organizers can create events by providing an event ID, event name, and maximum ticket supply.
- **Ticket Registration:** Students can register for an event using their Stellar wallet addresses.
- **Duplicate Registration Prevention:** Each wallet address can only register for one ticket per event.
- **Ticket Supply Control:** The smart contract prevents ticket registration when the maximum ticket supply has been reached.
- **Organizer Authorization:** Only the organizer who created the event can perform attendee check-ins.
- **Attendance Check-in:** Organizers can confirm attendee participation, and each ticket can only be checked in once.
- **Event Statistics:** Anyone can retrieve the number of issued tickets and the remaining ticket supply.
- **Ticket Status Verification:** Anyone can check whether a wallet address has registered for an event and whether the ticket has been checked in.
- **Timestamp Recording:** The contract records ticket issuance and check-in timestamps using the ledger timestamp.

## Usage Instructions

### 1. Prerequisites

Before interacting with the contract, make sure you have:

- Rust and the Soroban development environment installed.
- Stellar CLI installed and configured.
- A Stellar wallet funded with test XLM on the Testnet.
- A deployed ClubTicket smart contract and its contract ID.

### 2. Create an Event

The organizer creates an event by specifying the event ID, event name, maximum ticket supply, and organizer wallet address.

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- create_event --event_id 1 --name "Workshop Fintech" --max_tickets 100 --organizer student
```

### 3. Register for a Ticket

A student registers for an event by providing the event ID and their wallet address.

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- register_ticket --event_id 1 --attendee student
```

### 4. Check Ticket Status

Users can check whether a wallet has registered for an event and whether the ticket has been checked in.

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- get_ticket_status --event_id 1 --attendee student
```

The function returns two Boolean values:

- First value: Whether the attendee has a ticket.
- Second value: Whether the attendee has checked in.

### 5. Check In an Attendee

The event organizer confirms an attendee's participation by providing the event ID, attendee address, and organizer address.

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- check_in --event_id 1 --attendee student --organizer student
```

Only the organizer recorded when the event was created can successfully perform this operation.

### 6. View Event Statistics

Anyone can retrieve the number of issued tickets and the remaining ticket supply.

```bash
stellar contract invoke --id my-contract --source-account student --network testnet -- get_event_stats --event_id 1
```

The function returns two values:

- First value: Total number of issued tickets.
- Second value: Number of remaining tickets.

**Note:** Replace `my-contract` and `student` with your configured contract alias and Stellar wallet alias when necessary. Use a unique event ID for each new event.

## Future Scope

The following features are potential improvements that are not currently implemented in the smart contract:

- **Ticket Cancellation:** Allow attendees to cancel their registered tickets under defined conditions.
- **Ticket Transfer:** Enable users to transfer tickets to other wallet addresses.
- **QR Code Integration:** Generate QR codes for easier ticket verification and event check-in.
- **Event Management:** Add functions to update event information or manage event status.
- **Refund Mechanism:** Support automated refunds for eligible cancelled tickets.
- **Web-Based User Interface:** Develop a website or dashboard for organizers and students to interact with the smart contract without using command-line tools.
- **Multiple Organizer Management:** Support more flexible organizer permissions for event management.

## Technology Stack

- **Rust:** Programming language used to implement the smart contract.
- **Soroban SDK:** Framework for developing and interacting with smart contracts on Stellar.
- **Stellar Blockchain:** Blockchain network used to store and execute contract data.
- **Stellar Soroban Smart Contracts:** On-chain logic for event creation, ticket registration, attendance check-in, and information retrieval.
- **Stellar CLI:** Command-line interface used to deploy and invoke the smart contract.
- **Stellar Testnet:** Network used for development, deployment, and testing.

## Contract Detail

- **Contract ID:**
- **Deployer:**

![Contract on Stellar Expert](image.png)