//! Low-level design, lesson 03: a parking lot with enums and traits (reference solutions).
//!
//! Times are whole minutes that the caller passes in, prices are whole cents.

use std::error::Error;
use std::fmt;

/// The order matters: `Small < Medium < Large`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Size {
    Small,
    Medium,
    Large,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Vehicle {
    pub plate: String,
    pub size: Size,
}

/// One vehicle on one spot, from the entry to the exit.
#[derive(Debug)]
struct Stay {
    vehicle: Vehicle,
    entered: u32,
}

#[derive(Debug)]
pub struct Spot {
    pub floor: u32,
    pub number: u32,
    pub size: Size,
    stay: Option<Stay>,
}

impl Spot {
    pub fn new(floor: u32, number: u32, size: Size) -> Self {
        Spot {
            floor,
            number,
            size,
            stay: None,
        }
    }

    pub fn is_free(&self) -> bool {
        self.stay.is_none()
    }

    /// A vehicle fits if the spot is at least as large.
    pub fn fits(&self, size: Size) -> bool {
        size <= self.size
    }
}

/// Proof that a vehicle is inside. It has private fields and no `Clone`: only `enter` makes one,
/// and `leave` takes it away.
#[derive(Debug, PartialEq, Eq)]
pub struct Ticket {
    spot: usize,
    plate: String,
}

/// Everything that the parking lot can refuse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Full,
    AlreadyInside,
    UnknownVehicle,
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Refusal::Full => "no suitable spot is free",
            Refusal::AlreadyInside => "this plate is already inside",
            Refusal::UnknownVehicle => "this vehicle is not here",
        })
    }
}

impl Error for Refusal {}

/// How much does a stay cost?
pub trait Tariff {
    fn price(&self, size: Size, minutes: u32) -> u32;
}

/// Every started hour costs the same, but at most `max_hours` are charged for each 24 hours.
pub struct HourlyTariff {
    pub cents_per_hour: u32,
    pub max_hours: u32,
}

impl Tariff for HourlyTariff {
    /// Medium pays the normal price, small half of it, large double. A stay of 0 minutes costs one hour.
    fn price(&self, size: Size, minutes: u32) -> u32 {
        let hours = minutes.div_ceil(60).max(1);
        let charged = hours / 24 * self.max_hours + (hours % 24).min(self.max_hours);
        let full = charged * self.cents_per_hour;
        match size {
            Size::Small => full / 2,
            Size::Medium => full,
            Size::Large => full * 2,
        }
    }
}

/// Which free spot is the best? The smallest rank wins.
pub trait Choose {
    fn rank(&self, spot: &Spot) -> (Size, u32, u32);
}

/// The smallest spot that fits, then the lowest floor, then the lowest number.
pub struct SmallestFit;

impl Choose for SmallestFit {
    fn rank(&self, spot: &Spot) -> (Size, u32, u32) {
        (spot.size, spot.floor, spot.number)
    }
}

pub struct ParkingLot<C: Choose, T: Tariff> {
    spots: Vec<Spot>,
    choose: C,
    tariff: T,
}

impl<C: Choose, T: Tariff> ParkingLot<C, T> {
    pub fn new(spots: Vec<Spot>, choose: C, tariff: T) -> Self {
        ParkingLot {
            spots,
            choose,
            tariff,
        }
    }

    pub fn free(&self) -> usize {
        self.spots.iter().filter(|s| s.is_free()).count()
    }

    /// Index of the spot on which this plate stands.
    fn find(&self, plate: &str) -> Option<usize> {
        self.spots.iter().position(|s| {
            s.stay
                .as_ref()
                .is_some_and(|stay| stay.vehicle.plate == plate)
        })
    }

    /// Park on the best free spot and hand out the ticket.
    pub fn enter(&mut self, vehicle: Vehicle, now: u32) -> Result<Ticket, Refusal> {
        if self.find(&vehicle.plate).is_some() {
            return Err(Refusal::AlreadyInside);
        }
        let (spot, _) = self
            .spots
            .iter()
            .enumerate()
            .filter(|(_, s)| s.is_free() && s.fits(vehicle.size))
            .min_by_key(|(_, s)| self.choose.rank(s))
            .ok_or(Refusal::Full)?;
        let plate = vehicle.plate.clone();
        self.spots[spot].stay = Some(Stay {
            vehicle,
            entered: now,
        });
        Ok(Ticket { spot, plate })
    }

    /// Free the spot and return the price. The ticket is moved in, so it can't be used again.
    pub fn leave(&mut self, ticket: Ticket, now: u32) -> Result<u32, Refusal> {
        if self.find(&ticket.plate) != Some(ticket.spot) {
            return Err(Refusal::UnknownVehicle); // a ticket of another parking lot
        }
        self.release(ticket.spot, now)
    }

    /// Without a ticket: find the vehicle by its plate; `fee` is added to the price.
    pub fn leave_without_ticket(
        &mut self,
        plate: &str,
        now: u32,
        fee: u32,
    ) -> Result<u32, Refusal> {
        let spot = self.find(plate).ok_or(Refusal::UnknownVehicle)?;
        Ok(self.release(spot, now)? + fee)
    }

    fn release(&mut self, spot: usize, now: u32) -> Result<u32, Refusal> {
        let stay = self.spots[spot]
            .stay
            .take()
            .ok_or(Refusal::UnknownVehicle)?;
        Ok(self.tariff.price(stay.vehicle.size, now - stay.entered))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};
    use std::thread;

    const TARIFF: HourlyTariff = HourlyTariff {
        cents_per_hour: 200,
        max_hours: 8,
    };

    fn vehicle(plate: &str, size: Size) -> Vehicle {
        Vehicle {
            plate: plate.to_string(),
            size,
        }
    }

    fn lot(sizes: &[Size]) -> ParkingLot<SmallestFit, HourlyTariff> {
        let spots = sizes
            .iter()
            .zip(1..)
            .map(|(&size, n)| Spot::new(1, n, size));
        ParkingLot::new(spots.collect(), SmallestFit, TARIFF)
    }

    #[test]
    fn a_vehicle_fits_into_its_size_or_a_larger_one() {
        let spot = Spot::new(1, 1, Size::Medium);
        assert!(spot.fits(Size::Small) && spot.fits(Size::Medium));
        assert!(!spot.fits(Size::Large));
    }

    #[test]
    fn every_started_hour_costs_up_to_the_day_maximum() {
        let price = |minutes| TARIFF.price(Size::Medium, minutes);
        assert_eq!([price(0), price(60), price(61)], [200, 200, 400]);
        assert_eq!([price(8 * 60), price(24 * 60)], [1600, 1600]);
        assert_eq!(price(24 * 60 + 1), 1800);
        assert_eq!(TARIFF.price(Size::Small, 60), 100);
        assert_eq!(TARIFF.price(Size::Large, 60), 400);
    }

    #[test]
    fn the_smallest_fitting_spot_is_used() {
        let mut lot = lot(&[Size::Large, Size::Medium]);
        let ticket = lot.enter(vehicle("A", Size::Small), 0).unwrap();
        assert_eq!(ticket.spot, 1);
        lot.enter(vehicle("B", Size::Large), 0).unwrap();
        assert_eq!(lot.enter(vehicle("C", Size::Small), 0), Err(Refusal::Full));
    }

    #[test]
    fn a_plate_can_be_inside_only_once() {
        let mut lot = lot(&[Size::Medium, Size::Medium]);
        let ticket = lot.enter(vehicle("A", Size::Medium), 0).unwrap();
        let again = lot.enter(vehicle("A", Size::Medium), 5);
        assert_eq!(again, Err(Refusal::AlreadyInside));
        assert_eq!(lot.leave(ticket, 90), Ok(400));
        assert_eq!(lot.free(), 2);
    }

    #[test]
    fn a_ticket_of_another_lot_is_refused() {
        let mut here = lot(&[Size::Medium]);
        let mut there = lot(&[Size::Medium]);
        let ticket = there.enter(vehicle("A", Size::Medium), 0).unwrap();
        assert_eq!(here.leave(ticket, 10), Err(Refusal::UnknownVehicle));
    }

    #[test]
    fn a_lost_ticket_costs_a_fee() {
        let mut lot = lot(&[Size::Medium]);
        lot.enter(vehicle("A", Size::Medium), 0).unwrap();
        let unknown = lot.leave_without_ticket("B", 60, 1000);
        assert_eq!(unknown, Err(Refusal::UnknownVehicle));
        assert_eq!(lot.leave_without_ticket("A", 60, 1000), Ok(1200));
        assert_eq!(lot.free(), 1);
    }

    #[test]
    fn many_entrances_never_share_a_spot() {
        let lot = Arc::new(Mutex::new(lot(&[Size::Medium; 5])));
        let entrances: Vec<_> = (0..8)
            .map(|n| {
                let lot = Arc::clone(&lot);
                thread::spawn(move || {
                    let car = vehicle(&format!("CAR {n}"), Size::Medium);
                    lot.lock().unwrap().enter(car, 0).is_ok()
                })
            })
            .collect();
        let results: Vec<bool> = entrances.into_iter().map(|t| t.join().unwrap()).collect();
        let inside = results.iter().filter(|&&ok| ok).count();
        assert_eq!(inside, 5);
        assert_eq!(lot.lock().unwrap().free(), 0);
    }
}
