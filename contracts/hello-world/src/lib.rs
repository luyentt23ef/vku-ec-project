
#![no_std]

use soroban_sdk::{
    contract, contracterror, contractimpl, contracttype,
    Address, Env, String,
};

// Lưu thông tin của một sự kiện.
#[contracttype]
#[derive(Clone)]
pub struct Event {
    pub name: String,
    pub organizer: Address,
    pub max_tickets: u32,
    pub issued_tickets: u32,
}

// Lưu trạng thái vé của từng sinh viên.
#[contracttype]
#[derive(Clone)]
pub struct Ticket {
    pub checked_in: bool,
    pub issued_at: u64,
    pub checked_in_at: u64,
}

// Khóa dùng để truy xuất dữ liệu trong Persistent Storage.
#[contracttype]
pub enum DataKey {
    Event(u32),
    Ticket(u32, Address),
}

// Các mã lỗi của smart contract.
#[contracterror]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Error {
    EventAlreadyExists = 1,
    EventNotFound = 2,
    InvalidMaxTickets = 3,
    SoldOut = 4,
    AlreadyHasTicket = 5,
    NotOrganizer = 6,
    TicketNotFound = 7,
    AlreadyCheckedIn = 8,
}

#[contract]
pub struct ClubTicket;

#[contractimpl]
impl ClubTicket {

    // Ban tổ chức tạo sự kiện và thiết lập số vé tối đa.
    pub fn create_event(
        env: Env,
        event_id: u32,
        name: String,
        max_tickets: u32,
        organizer: Address,
    ) -> Result<(), Error> {
        organizer.require_auth();

        if env.storage().persistent().has(&DataKey::Event(event_id)) {
            return Err(Error::EventAlreadyExists);
        }

        if max_tickets == 0 {
            return Err(Error::InvalidMaxTickets);
        }

        let event = Event {
            name,
            organizer,
            max_tickets,
            issued_tickets: 0,
        };

        env.storage()
            .persistent()
            .set(&DataKey::Event(event_id), &event);

        Ok(())
    }

    // Sinh viên đăng ký nhận một vé cho sự kiện.
    pub fn register_ticket(
        env: Env,
        event_id: u32,
        attendee: Address,
    ) -> Result<(), Error> {
        attendee.require_auth();

        let event_key = DataKey::Event(event_id);

        let mut event: Event = env.storage()
            .persistent()
            .get(&event_key)
            .ok_or(Error::EventNotFound)?;

        let ticket_key = DataKey::Ticket(event_id, attendee.clone());

        if env.storage().persistent().has(&ticket_key) {
            return Err(Error::AlreadyHasTicket);
        }

        if event.issued_tickets >= event.max_tickets {
            return Err(Error::SoldOut);
        }

        let ticket = Ticket {
            checked_in: false,
            issued_at: env.ledger().timestamp(),
            checked_in_at: 0,
        };

        event.issued_tickets += 1;

        env.storage().persistent().set(&ticket_key, &ticket);
        env.storage().persistent().set(&event_key, &event);

        Ok(())
    }

    // Ban tổ chức xác nhận sinh viên đã tham gia sự kiện.
    pub fn check_in(
        env: Env,
        event_id: u32,
        attendee: Address,
        organizer: Address,
    ) -> Result<(), Error> {
        organizer.require_auth();

        let event: Event = env.storage()
            .persistent()
            .get(&DataKey::Event(event_id))
            .ok_or(Error::EventNotFound)?;

        if event.organizer != organizer {
            return Err(Error::NotOrganizer);
        }

        let ticket_key = DataKey::Ticket(event_id, attendee);

        let mut ticket: Ticket = env.storage()
            .persistent()
            .get(&ticket_key)
            .ok_or(Error::TicketNotFound)?;

        if ticket.checked_in {
            return Err(Error::AlreadyCheckedIn);
        }

        ticket.checked_in = true;
        ticket.checked_in_at = env.ledger().timestamp();

        env.storage().persistent().set(&ticket_key, &ticket);

        Ok(())
    }

    // Bất kỳ ai cũng có thể xem số vé đã phát và số vé còn lại.
    pub fn get_event_stats(
        env: Env,
        event_id: u32,
    ) -> Result<(u32, u32), Error> {
        let event: Event = env.storage()
            .persistent()
            .get(&DataKey::Event(event_id))
            .ok_or(Error::EventNotFound)?;

        let remaining = event.max_tickets - event.issued_tickets;

        Ok((event.issued_tickets, remaining))
    }

    // Kiểm tra sinh viên đã có vé và đã check-in hay chưa.
    pub fn get_ticket_status(
        env: Env,
        event_id: u32,
        attendee: Address,
    ) -> Result<(bool, bool), Error> {
        if !env.storage().persistent().has(&DataKey::Event(event_id)) {
            return Err(Error::EventNotFound);
        }

        let ticket_key = DataKey::Ticket(event_id, attendee);

        let ticket: Option<Ticket> = env.storage()
            .persistent()
            .get(&ticket_key);

        match ticket {
            Some(ticket) => Ok((true, ticket.checked_in)),
            None => Ok((false, false)),
        }
    }
}
