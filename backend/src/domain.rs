use crate::profile::{ProfileInput, TravelerProfile};
use crate::routes::{self, Pin};
use chrono::{DateTime, NaiveDateTime, Utc};
use chrono_tz::Tz;
use serde::{Deserialize, Deserializer, Serialize, de::Error as _};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Deserialize)]
pub struct Trip {
    pub title: String,
    pub timezone: TzName,
    pub people: Vec<String>,
    #[serde(default = "demo_account_holders")]
    pub account_holders: BTreeSet<usize>,
    #[serde(default)]
    pub owner: usize,
    #[serde(default)]
    companion_permissions: BTreeMap<usize, DateTime<Utc>>,
    #[serde(default)]
    profiles: BTreeMap<usize, TravelerProfile>,
    #[serde(default)]
    former_account_holders: BTreeSet<usize>,
    pub stops: Vec<Stop>,
    #[serde(default)]
    pub places: Vec<SavedPlace>,
    #[serde(default)]
    pub hotel: Option<usize>,
    pub bills: Vec<Bill>,
    #[serde(default)]
    pub shopping: Vec<ShoppingItem>,
    #[serde(default)]
    pub repayments: Vec<Repayment>,
    #[serde(default)]
    pub last_move: Option<MoveMode>,
    #[serde(default)]
    pub consecutive_moves: u32,
    #[serde(default)]
    pub move_default: Option<MoveMode>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TzName(pub String);

#[derive(Clone, Serialize, Deserialize)]
pub struct Stop {
    pub title: String,
    pub place: String,
    pub tag: String,
    pub timezone: TzName,
    pub start: Option<DateTime<Utc>>,
    pub return_to_hotel: bool,
    #[serde(default)]
    pub pin: Option<Pin>,
    #[serde(default)]
    pub saved_place_name: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct SavedPlace {
    pub title: String,
    pub address: String,
    pub kind: PlaceKind,
    pub pin: Option<Pin>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaceKind {
    Home,
    Hotel,
    Food,
    Other,
}

impl PlaceKind {
    pub fn is_lodging(self) -> bool {
        matches!(self, Self::Home | Self::Hotel)
    }
}

#[derive(Serialize, Deserialize)]
pub struct ShoppingItem {
    pub title: String,
    pub needed: u32,
    pub purchased: u32,
    #[serde(default)]
    pub checked: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Bill {
    pub title: String,
    pub payer: usize,
    pub total: i64,
    pub shares: BTreeMap<usize, i64>,
}

impl Bill {
    fn open(&self) -> i64 {
        self.total - self.shares.values().sum::<i64>()
    }
}

fn demo_account_holders() -> BTreeSet<usize> {
    BTreeSet::from([0, 2])
}

#[derive(Serialize, Deserialize)]
pub struct Repayment {
    from: usize,
    to: usize,
    amount: i64,
    status: RepaymentStatus,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum RepaymentStatus {
    Pending,
    Confirmed,
    Declined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MoveMode {
    Only,
    Shift,
}

#[derive(Deserialize)]
#[serde(tag = "action", rename_all = "snake_case")]
pub enum Action {
    AddPerson {
        name: String,
        #[serde(default)]
        permission: bool,
        #[serde(flatten)]
        profile: ProfileInput,
    },
    UpdateProfile {
        id: usize,
        name: String,
        #[serde(default)]
        permission: bool,
        #[serde(flatten)]
        profile: ProfileInput,
    },
    SavePlace {
        title: String,
        address: String,
        kind: PlaceKind,
        latitude: Option<String>,
        longitude: Option<String>,
    },
    SetHotel {
        place: Option<usize>,
    },
    AddStop {
        title: String,
        #[serde(default)]
        place: String,
        saved_place: Option<usize>,
        tag: String,
        timezone: String,
        time: Option<String>,
        return_to_hotel: Option<String>,
        latitude: Option<String>,
        longitude: Option<String>,
    },
    Move {
        id: usize,
        time: String,
        mode: MoveMode,
    },
    MoveToIdeas {
        id: usize,
    },
    MoveDefault {
        mode: Option<MoveMode>,
    },
    RecordRepayment {
        from: usize,
        to: usize,
        amount: String,
    },
    ReviewRepayment {
        id: usize,
        reviewer: Option<usize>,
        confirm: bool,
    },
    ClaimOpenBill {
        id: usize,
        person: Option<usize>,
        amount: String,
    },
    SetShoppingChecked {
        id: usize,
        checked: bool,
    },
    AddShoppingItem {
        title: String,
        quantity: u32,
    },
    Bill {
        title: String,
        payer: usize,
        total: String,
        participants: Vec<usize>,
        #[serde(default, deserialize_with = "optional_index_map")]
        custom: Option<BTreeMap<usize, String>>,
        #[serde(default, deserialize_with = "index_map")]
        purchases: BTreeMap<usize, u32>,
    },
}

// JSON object keys reach internally tagged actions as strings.
fn parse_indices<T>(values: BTreeMap<String, T>) -> Result<BTreeMap<usize, T>, &'static str> {
    values
        .into_iter()
        .map(|(key, value)| {
            let id = key
                .parse::<usize>()
                .ok()
                .filter(|id| id.to_string() == key)
                .ok_or("Expected a numeric index.")?;
            Ok((id, value))
        })
        .collect()
}

fn index_map<'de, D, T>(input: D) -> Result<BTreeMap<usize, T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    parse_indices(BTreeMap::deserialize(input)?).map_err(D::Error::custom)
}

fn optional_index_map<'de, D, T>(input: D) -> Result<Option<BTreeMap<usize, T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<BTreeMap<String, T>>::deserialize(input)?
        .map(parse_indices)
        .transpose()
        .map_err(D::Error::custom)
}

pub(crate) fn required(value: String) -> Result<String, &'static str> {
    let value = value.trim();
    if value.is_empty() || value.chars().count() > 160 {
        return Err("Enter text between 1 and 160 characters.");
    }
    Ok(value.to_owned())
}

fn parse_time(value: &str, zone: Tz) -> Result<DateTime<Utc>, &'static str> {
    let time = NaiveDateTime::parse_from_str(value, "%Y-%m-%dT%H:%M")
        .map_err(|_| "Enter a valid date and time.")?;
    time.and_local_timezone(zone)
        .single()
        .map(|time| time.to_utc())
        .ok_or("Choose a local time that occurs exactly once.")
}

fn cents(value: &str) -> Result<i64, &'static str> {
    let invalid = "Enter an amount in reais with up to two decimal places.";
    let (whole, fraction) = value
        .trim()
        .split_once(['.', ','])
        .unwrap_or((value.trim(), ""));
    if whole.is_empty()
        || fraction.len() > 2
        || !whole
            .bytes()
            .chain(fraction.bytes())
            .all(|c| c.is_ascii_digit())
    {
        return Err(invalid);
    }
    let whole = whole.parse::<i64>().map_err(|_| invalid)?;
    let fraction = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<i64>().map_err(|_| invalid)? * 10,
        _ => fraction.parse::<i64>().map_err(|_| invalid)?,
    };
    if whole > 1_000_000 {
        return Err("Enter an amount of at most R$ 1.000.000,99.");
    }
    Ok(whole * 100 + fraction)
}

impl Trip {
    pub fn new(title: String, creator: String) -> Result<Self, &'static str> {
        Ok(Self {
            title: required(title)?,
            timezone: TzName("America/Sao_Paulo".into()),
            people: vec![required(creator)?],
            account_holders: BTreeSet::from([0]),
            owner: 0,
            companion_permissions: BTreeMap::new(),
            profiles: BTreeMap::new(),
            former_account_holders: BTreeSet::new(),
            stops: vec![],
            places: vec![],
            hotel: None,
            bills: vec![],
            shopping: vec![],
            repayments: vec![],
            last_move: None,
            consecutive_moves: 0,
            move_default: None,
        })
    }

    pub fn add_account_holder(&mut self, name: String) -> Result<usize, &'static str> {
        let name = required(name)?;
        let person = match self.people.iter().position(|existing| *existing == name) {
            Some(id) if self.account_holders.contains(&id) => {
                return Err("Choose a different trip display name.");
            }
            Some(_) => return Err("Choose a name different from an existing companion."),
            None => {
                let id = self.people.len();
                self.people.push(name);
                id
            }
        };
        self.account_holders.insert(person);
        Ok(person)
    }

    pub fn remove_account_holder(&mut self, person: usize) -> bool {
        self.account_holders.remove(&person);
        self.profiles.remove(&person);
        self.former_account_holders.insert(person);
        self.people[person] = format!("Former traveler {}", person + 1);
        let Some(&first_member) = self.account_holders.first() else {
            return false;
        };
        if self.owner == person {
            self.owner = first_member;
        }
        true
    }

    pub fn apply_as(&mut self, action: Action, person: usize) -> Result<(), &'static str> {
        match action {
            Action::AddPerson {
                permission: false, ..
            } => Err("Confirm that the companion agreed to share these details with this trip."),
            Action::UpdateProfile { id, .. } if !self.may_edit_profile(id, person) => {
                Err("You cannot edit this traveler’s profile.")
            }
            Action::UpdateProfile {
                id,
                permission: false,
                ..
            } if id != person => {
                Err("Confirm that the companion agreed to share these details with this trip.")
            }
            Action::ClaimOpenBill { id, amount, .. } => self.apply(Action::ClaimOpenBill {
                id,
                person: Some(person),
                amount,
            }),
            Action::ReviewRepayment { id, confirm, .. } => self.apply(Action::ReviewRepayment {
                id,
                confirm,
                reviewer: Some(person),
            }),
            Action::RecordRepayment { from, .. }
                if from != person
                    && (person != self.owner || self.account_holders.contains(&from)) =>
            {
                Err(
                    "Only the sender or the creator acting for a companion can record this repayment.",
                )
            }
            action => self.apply(action),
        }
    }

    pub fn may_edit_profile(&self, id: usize, viewer: usize) -> bool {
        id < self.people.len()
            && !self.former_account_holders.contains(&id)
            && (id == viewer || (viewer == self.owner && !self.account_holders.contains(&id)))
    }

    fn save_profile(&mut self, id: usize, profile: TravelerProfile) {
        if profile.age.is_some() || profile.photo.is_some() {
            self.profiles.insert(id, profile);
        } else {
            self.profiles.remove(&id);
        }
    }

    pub fn traveler_profiles(&self, viewer: Option<usize>) -> Vec<serde_json::Value> {
        self.people.iter().enumerate().map(|(id, name)| {
            let profile = self.profiles.get(&id);
            serde_json::json!({"id":id,"name":name,"age":profile.and_then(|profile| profile.age),
                "has_photo":profile.is_some_and(|profile| profile.photo.is_some()),
                "editable":viewer.is_none_or(|viewer| self.may_edit_profile(id, viewer))})
        }).collect()
    }

    pub fn apply(&mut self, action: Action) -> Result<(), &'static str> {
        match action {
            Action::AddPerson {
                name,
                permission,
                profile,
            } => {
                let name = required(name)?;
                if self.people.contains(&name) {
                    return Err("This traveler is already on the trip.");
                }
                let profile = profile.apply(TravelerProfile::default())?;
                self.save_profile(self.people.len(), profile);
                if permission {
                    self.companion_permissions
                        .insert(self.people.len(), Utc::now());
                }
                self.people.push(name);
            }
            Action::UpdateProfile {
                id,
                name,
                permission,
                profile,
            } => {
                if id >= self.people.len() || self.former_account_holders.contains(&id) {
                    return Err("Traveler profile not found.");
                }
                let name = required(name)?;
                if self
                    .people
                    .iter()
                    .enumerate()
                    .any(|(other, existing)| other != id && *existing == name)
                {
                    return Err("This traveler is already on the trip.");
                }
                // Build from a copy so invalid uploads leave every existing field intact.
                let current = self
                    .profiles
                    .get(&id)
                    .map(|current| TravelerProfile {
                        age: current.age,
                        photo: current.photo.clone(),
                    })
                    .unwrap_or_default();
                let profile = profile.apply(current)?;
                self.save_profile(id, profile);
                self.people[id] = name;
                if permission && !self.account_holders.contains(&id) {
                    self.companion_permissions.insert(id, Utc::now());
                }
            }
            Action::SavePlace {
                title,
                address,
                kind,
                latitude,
                longitude,
            } => {
                let title = required(title)?;
                if self
                    .places
                    .iter()
                    .any(|place| place.title.eq_ignore_ascii_case(&title))
                {
                    return Err("A saved place already has this name.");
                }
                self.places.push(SavedPlace {
                    title,
                    address: required(address)?,
                    kind,
                    pin: Pin::parse(
                        latitude.as_deref().unwrap_or(""),
                        longitude.as_deref().unwrap_or(""),
                    )?,
                });
            }
            Action::SetHotel { place } => {
                if place.is_some_and(|id| {
                    !self
                        .places
                        .get(id)
                        .is_some_and(|place| place.kind.is_lodging())
                }) {
                    return Err("Choose a saved hotel or home.");
                }
                self.hotel = place;
            }
            Action::AddStop {
                title,
                place,
                saved_place,
                tag,
                timezone,
                time,
                return_to_hotel,
                latitude,
                longitude,
            } => {
                let zone = timezone
                    .parse::<Tz>()
                    .map_err(|_| "Choose a valid time zone.")?;
                let start = time
                    .filter(|time| !time.is_empty())
                    .map(|time| parse_time(&time, zone))
                    .transpose()?;
                let (place, pin, saved_place_name) = match saved_place {
                    Some(id) => {
                        let saved = self.places.get(id).ok_or("Saved place not found.")?;
                        (saved.address.clone(), saved.pin, Some(saved.title.clone()))
                    }
                    None => (
                        required(place)?,
                        Pin::parse(
                            latitude.as_deref().unwrap_or(""),
                            longitude.as_deref().unwrap_or(""),
                        )?,
                        None,
                    ),
                };
                self.stops.push(Stop {
                    title: required(title)?,
                    place,
                    tag: required(tag)?,
                    timezone: TzName(timezone),
                    start,
                    return_to_hotel: return_to_hotel.is_some(),
                    pin,
                    saved_place_name,
                });
            }
            Action::Move { id, time, mode } => {
                let stop = self.stops.get(id).ok_or("Stop not found.")?;
                let zone = stop
                    .timezone
                    .0
                    .parse::<Tz>()
                    .map_err(|_| "Invalid time zone.")?;
                let start = parse_time(&time, zone)?;
                let changes = self.move_changes(id, start, mode)?;
                for change in changes {
                    self.stops[change.id].start = Some(change.start);
                }
                self.consecutive_moves = if self.last_move == Some(mode) {
                    self.consecutive_moves.saturating_add(1)
                } else {
                    1
                };
                self.last_move = Some(mode);
            }
            Action::MoveToIdeas { id } => {
                let stop = self.stops.get_mut(id).ok_or("Stop not found.")?;
                stop.start = None;
            }
            Action::MoveDefault { mode } => {
                self.move_default = mode;
                self.consecutive_moves = 0;
            }
            Action::RecordRepayment { from, to, amount } => {
                let amount = cents(&amount)?;
                let balance = self.balances().get(&(from, to)).copied().unwrap_or(0);
                let pending = self
                    .repayments
                    .iter()
                    .filter(|repayment| {
                        repayment.from == from
                            && repayment.to == to
                            && repayment.status == RepaymentStatus::Pending
                    })
                    .map(|repayment| repayment.amount)
                    .sum::<i64>();
                if amount <= 0 || amount > balance - pending {
                    return Err("Enter a positive amount within the balance available to repay.");
                }
                self.repayments.push(Repayment {
                    from,
                    to,
                    amount,
                    status: RepaymentStatus::Pending,
                });
            }
            Action::ReviewRepayment {
                id,
                reviewer,
                confirm,
            } => {
                let repayment = self.repayments.get_mut(id).ok_or("Repayment not found.")?;
                if reviewer != Some(repayment.reviewer(&self.account_holders, self.owner)) {
                    return Err(
                        "Only the recipient or their designated trip creator can review this repayment.",
                    );
                }
                if repayment.status != RepaymentStatus::Pending {
                    return Err("This repayment has already been reviewed.");
                }
                repayment.status = if confirm {
                    RepaymentStatus::Confirmed
                } else {
                    RepaymentStatus::Declined
                };
            }
            Action::ClaimOpenBill { id, person, amount } => {
                let person = person
                    .filter(|person| {
                        *person < self.people.len() && !self.former_account_holders.contains(person)
                    })
                    .ok_or("Choose a current traveler.")?;
                let bill = self.bills.get_mut(id).ok_or("Bill not found.")?;
                let amount = cents(&amount)?;
                if amount <= 0 || amount > bill.open() {
                    return Err("Enter a positive amount within the bill's open balance.");
                }
                *bill.shares.entry(person).or_default() += amount;
            }
            Action::SetShoppingChecked { id, checked } => {
                let item = self
                    .shopping
                    .get_mut(id)
                    .ok_or("Shopping item not found.")?;
                item.checked = checked;
            }
            Action::AddShoppingItem { title, quantity } => {
                if !(1..=10_000).contains(&quantity) {
                    return Err("Enter a whole quantity between 1 and 10,000.");
                }
                self.shopping.push(ShoppingItem {
                    title: required(title)?,
                    needed: quantity,
                    purchased: 0,
                    checked: false,
                });
            }
            Action::Bill {
                title,
                payer,
                total,
                participants,
                custom,
                purchases,
            } => {
                let title = required(title)?;
                for (&id, &quantity) in &purchases {
                    let item = self.shopping.get(id).ok_or("Shopping item not found.")?;
                    if quantity > item.needed - item.purchased {
                        return Err("A purchase exceeds the quantity still needed.");
                    }
                }
                let total = cents(&total)?;
                let participants = participants.into_iter().collect::<BTreeSet<_>>();
                if payer >= self.people.len()
                    || participants.iter().any(|&id| id >= self.people.len())
                {
                    return Err("Choose travelers on this trip.");
                }
                if participants.is_empty() || total == 0 {
                    return Err("Choose participants and enter a positive bill total.");
                }
                let shares = match custom {
                    Some(amounts) => {
                        if amounts.keys().any(|id| !participants.contains(id)) {
                            return Err("Only selected travelers can have shares.");
                        }
                        participants
                            .into_iter()
                            .map(|id| {
                                let value =
                                    amounts.get(&id).map(String::as_str).unwrap_or("").trim();
                                Ok((id, if value.is_empty() { 0 } else { cents(value)? }))
                            })
                            .collect::<Result<BTreeMap<_, _>, &'static str>>()?
                    }
                    None => {
                        let count = participants.len() as i64;
                        participants
                            .into_iter()
                            .enumerate()
                            .map(|(position, id)| {
                                (
                                    id,
                                    total / count + i64::from((position as i64) < total % count),
                                )
                            })
                            .collect()
                    }
                };
                if shares.values().sum::<i64>() > total {
                    return Err("Shares exceed the bill total.");
                }
                for (id, quantity) in purchases {
                    self.shopping[id].purchased += quantity;
                }
                self.bills.push(Bill {
                    title,
                    payer,
                    total,
                    shares,
                });
            }
        }
        Ok(())
    }

    pub fn preview(
        &self,
        id: usize,
        time: &str,
        mode: MoveMode,
    ) -> Result<Vec<MoveChange>, &'static str> {
        let stop = self.stops.get(id).ok_or("Stop not found.")?;
        let zone = stop
            .timezone
            .0
            .parse::<Tz>()
            .map_err(|_| "Invalid time zone.")?;
        self.move_changes(id, parse_time(time, zone)?, mode)
    }

    fn move_changes(
        &self,
        id: usize,
        start: DateTime<Utc>,
        mode: MoveMode,
    ) -> Result<Vec<MoveChange>, &'static str> {
        let stop = &self.stops[id];
        let mut changes = vec![MoveChange::new(id, stop, start)];
        if let (MoveMode::Shift, Some(old)) = (mode, stop.start) {
            let delta = start - old;
            for (other_id, other) in self.stops.iter().enumerate() {
                if let Some(time) = other.start
                    && time > old
                    && day(other, time) == day(stop, old)
                {
                    let shifted = time
                        .checked_add_signed(delta)
                        .ok_or("Shift is outside the calendar range.")?;
                    changes.push(MoveChange::new(other_id, other, shifted));
                }
            }
        }
        Ok(changes)
    }

    fn balances(&self) -> BTreeMap<(usize, usize), i64> {
        let mut amounts = BTreeMap::<(usize, usize), i64>::new();
        for bill in &self.bills {
            for (&debtor, &amount) in &bill.shares {
                if debtor != bill.payer {
                    *amounts.entry((debtor, bill.payer)).or_default() += amount;
                    *amounts.entry((bill.payer, debtor)).or_default() -= amount;
                }
            }
        }
        for repayment in self
            .repayments
            .iter()
            .filter(|item| item.status == RepaymentStatus::Confirmed)
        {
            *amounts.entry((repayment.from, repayment.to)).or_default() -= repayment.amount;
            *amounts.entry((repayment.to, repayment.from)).or_default() += repayment.amount;
        }
        amounts.retain(|_, amount| *amount > 0);
        amounts
    }

    pub fn next_start(&self, now: DateTime<Utc>) -> Option<DateTime<Utc>> {
        self.stops
            .iter()
            .filter_map(|stop| stop.start)
            .filter(|start| *start >= now)
            .min()
    }

    pub fn view(&self) -> serde_json::Value {
        self.view_at(Utc::now())
    }

    pub fn view_at(&self, now: DateTime<Utc>) -> serde_json::Value {
        let mut days = BTreeMap::<String, Vec<_>>::new();
        let mut backlog = vec![];
        let mut ordered = self.stops.iter().enumerate().collect::<Vec<_>>();
        ordered.sort_by_key(|(_, stop)| stop.start);
        for (id, stop) in ordered {
            let local = stop.start.map(|time| local_time(stop, time));
            let value = serde_json::json!({"id": id, "stop": stop, "local": local,
                "navigation": routes::navigation(stop)});
            match stop.start {
                Some(time) => days.entry(day(stop, time)).or_default().push(value),
                None => backlog.push(value),
            }
        }
        let bills = self
            .bills
            .iter()
            .enumerate()
            .map(|(id, bill)| {
                let open = bill.open();
                serde_json::json!({"id": id, "title": bill.title, "payer": self.people[bill.payer],
                "total": money(bill.total), "open": money(open), "warning": open > 0})
            })
            .collect::<Vec<_>>();
        let debts = self.balances().into_iter().map(|((from, to), amount)| {
            let pending = self.repayments.iter().filter(|item| item.from == from && item.to == to
                && item.status == RepaymentStatus::Pending).map(|item| item.amount).sum::<i64>();
            serde_json::json!({"from": self.people[from], "to": self.people[to], "amount": money(amount),
                "from_id": from, "to_id": to, "can_record": amount > pending})
        }).collect::<Vec<_>>();
        let repayments = self.repayments.iter().enumerate().map(|(id, item)| {
            let reviewer = item.reviewer(&self.account_holders, self.owner);
            serde_json::json!({"id": id, "from": self.people[item.from], "to": self.people[item.to],
                "amount": money(item.amount), "status": item.status,
                "reviewer_id": reviewer, "reviewer": self.people[reviewer]})
        }).collect::<Vec<_>>();
        let shopping = self
            .shopping
            .iter()
            .enumerate()
            .map(|(id, item)| {
                serde_json::json!({"id": id, "title": item.title, "needed": item.needed,
                "purchased": item.purchased, "remaining": item.needed - item.purchased,
                    "checked": item.checked || item.purchased == item.needed})
            })
            .collect::<Vec<_>>();
        let places = self
            .places
            .iter()
            .enumerate()
            .map(|(id, place)| {
                serde_json::json!({"id": id, "place": place, "lodging": place.kind.is_lodging(),
                "navigation": routes::directions(&place.address, place.pin)})
            })
            .collect::<Vec<_>>();
        let hotel = self.hotel.and_then(|id| self.places.get(id));
        serde_json::json!({"title": self.title, "shopping": shopping, "timezone": self.timezone, "people":self.people,"account_holders":self.account_holders,
            "days": days, "backlog": backlog, "bills": bills, "debts": debts, "repayments": repayments, "routes": routes::view(&self.stops, hotel, now),
            "places": places, "hotel_id": self.hotel,
            "total": money(self.bills.iter().map(|bill| bill.total).sum()),
            "open": money(self.bills.iter().map(Bill::open).sum()),
            "move_default": self.move_default,
            "suggested_default": self.last_move.filter(|mode| self.consecutive_moves >= 3 && Some(*mode) != self.move_default)})
    }
}

impl Repayment {
    fn reviewer(&self, account_holders: &BTreeSet<usize>, owner: usize) -> usize {
        if account_holders.contains(&self.to) {
            self.to
        } else {
            owner
        }
    }
}

#[derive(Serialize)]
pub struct MoveChange {
    id: usize,
    title: String,
    local: String,
    start: DateTime<Utc>,
}

impl MoveChange {
    fn new(id: usize, stop: &Stop, start: DateTime<Utc>) -> Self {
        Self {
            id,
            title: stop.title.clone(),
            local: local_time(stop, start),
            start,
        }
    }
}

pub(crate) fn local_time(stop: &Stop, time: DateTime<Utc>) -> String {
    let zone = stop.timezone.0.parse::<Tz>().unwrap_or(chrono_tz::UTC);
    time.with_timezone(&zone)
        .format("%Y-%m-%dT%H:%M")
        .to_string()
}

pub(crate) fn day(stop: &Stop, time: DateTime<Utc>) -> String {
    local_time(stop, time)[..10].to_owned()
}

fn money(cents: i64) -> String {
    let whole = (cents / 100).to_string();
    let groups = whole
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(|chunk| std::str::from_utf8(chunk).unwrap())
        .collect::<Vec<_>>();
    format!("R$ {},{:02}", groups.join("."), cents % 100)
}

pub(crate) fn url_query(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

pub fn sample() -> Trip {
    let zone = chrono_tz::America::Sao_Paulo;
    let data = [
        (
            "Pick up the rental car",
            "São Paulo, SP",
            "Drive",
            Some("2027-02-19T08:30"),
        ),
        (
            "Coffee in Paraty",
            "Centro Histórico, Paraty, RJ",
            "Food",
            Some("2027-02-19T13:30"),
        ),
        (
            "Check in at the pousada",
            "Jabaquara, Paraty, RJ",
            "Stay",
            Some("2027-02-19T16:00"),
        ),
        (
            "Walk to Praia do Sono",
            "Vila Oratório, Paraty, RJ",
            "Outdoors",
            Some("2027-02-20T09:00"),
        ),
        (
            "Browse the bookshops",
            "Centro Histórico, Paraty, RJ",
            "Explore",
            None,
        ),
    ];
    Trip {
        title: "Costa Verde road trip".into(),
        timezone: TzName(zone.to_string()),
        account_holders: demo_account_holders(),
        owner: 0,
        companion_permissions: BTreeMap::new(),
        profiles: BTreeMap::new(),
        former_account_holders: BTreeSet::new(),
        people: ["Bia", "Caio", "Luiza"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        stops: data
            .into_iter()
            .map(|(title, place, tag, time)| Stop {
                title: title.into(),
                place: place.into(),
                tag: tag.into(),
                timezone: TzName(zone.to_string()),
                start: time.map(|time| parse_time(time, zone).unwrap()),
                return_to_hotel: false,
                pin: None,
                saved_place_name: None,
            })
            .collect(),
        places: vec![],
        hotel: None,
        bills: vec![Bill {
            title: "Road snacks".into(),
            payer: 2,
            total: 5000,
            shares: BTreeMap::from([(0, 2000), (1, 1500)]),
        }],
        shopping: vec![],
        repayments: vec![],
        last_move: None,
        consecutive_moves: 0,
        move_default: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moving_a_stop_to_ideas_preserves_its_id_and_removes_it_from_the_route() {
        let mut trip = sample();
        let id = 0;
        let now = trip.stops[id].start.unwrap();
        let mut expected = serde_json::to_value(&trip.stops[id]).unwrap();
        expected["start"] = serde_json::Value::Null;
        assert_eq!(trip.view_at(now)["routes"]["next"]["id"], id);

        trip.apply_as(Action::MoveToIdeas { id }, 0).unwrap();

        let view = trip.view_at(now);
        let idea = view["backlog"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == id)
            .unwrap();
        assert_eq!(idea["stop"], expected);
        assert_ne!(view["routes"]["next"]["id"], id);
        for route in view["routes"]["days"].as_object().unwrap().values() {
            assert!(
                route["stops"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .all(|stop| stop["id"] != id)
            );
        }
    }

    #[test]
    fn shift_previews_later_stops_on_the_original_local_day() {
        let mut trip = sample();
        let following_day = trip.stops[3].start;
        let preview = trip
            .preview(1, "2027-02-19T14:00", MoveMode::Shift)
            .unwrap();
        assert_eq!(
            preview.iter().map(|change| change.id).collect::<Vec<_>>(),
            vec![1, 2]
        );
        assert_eq!(preview[1].local, "2027-02-19T16:30");
        assert_eq!(
            local_time(&trip.stops[2], trip.stops[2].start.unwrap()),
            "2027-02-19T16:00"
        );
        trip.apply(Action::Move {
            id: 1,
            time: "2027-02-19T14:00".into(),
            mode: MoveMode::Shift,
        })
        .unwrap();
        assert_eq!(trip.stops[2].start, Some(preview[1].start));
        assert_eq!(trip.stops[3].start, following_day);
        assert!(trip.stops[4].start.is_none());
    }

    #[test]
    fn three_matching_moves_suggest_a_default() {
        let mut trip = sample();
        for minute in ["32", "34", "36"] {
            trip.apply(Action::Move {
                id: 0,
                time: format!("2027-02-19T08:{minute}"),
                mode: MoveMode::Only,
            })
            .unwrap();
        }
        assert_eq!(trip.view()["suggested_default"], "only");
        trip.apply(Action::MoveDefault {
            mode: Some(MoveMode::Only),
        })
        .unwrap();
        assert_eq!(trip.view()["move_default"], "only");
        assert!(trip.view()["suggested_default"].is_null());
    }

    #[test]
    fn custom_balance_is_unassigned_and_does_not_charge_excluded_payer() {
        let mut trip = sample();
        trip.bills.clear();
        trip.apply(Action::Bill {
            title: "Groceries".into(),
            payer: 2,
            total: "50,00".into(),
            participants: vec![0, 1],
            custom: Some(BTreeMap::from([(0, "20".into()), (1, "15".into())])),
            purchases: BTreeMap::new(),
        })
        .unwrap();
        let view = trip.view();
        assert_eq!(view["bills"][0]["open"], "R$ 15,00");
        assert_eq!(view["bills"][0]["warning"], true);
        assert_eq!(
            view["debts"],
            serde_json::json!([
                {"from":"Bia", "to":"Luiza", "amount":"R$ 20,00", "from_id":0, "to_id":2, "can_record":true},
                {"from":"Caio", "to":"Luiza", "amount":"R$ 15,00", "from_id":1, "to_id":2, "can_record":true},
            ])
        );
    }

    #[test]
    fn repayment_reserves_pending_amount_and_posts_once_when_confirmed() {
        let mut trip = sample();
        let record = || Action::RecordRepayment {
            from: 0,
            to: 2,
            amount: "12".into(),
        };
        trip.apply(record()).unwrap();
        assert!(trip.apply(record()).is_err());
        assert_eq!(trip.balances()[&(0, 2)], 2000);
        assert!(
            trip.apply(Action::ReviewRepayment {
                id: 0,
                reviewer: Some(1),
                confirm: true
            })
            .is_err()
        );
        let confirm = || Action::ReviewRepayment {
            id: 0,
            reviewer: Some(2),
            confirm: true,
        };
        trip.apply(confirm()).unwrap();
        assert_eq!(trip.balances()[&(0, 2)], 800);
        assert!(trip.apply(confirm()).is_err());
        assert_eq!(trip.view()["open"], "R$ 15,00");
    }

    #[test]
    fn creator_can_decline_for_companion_and_release_pending_amount() {
        let mut trip = sample();
        trip.apply(Action::Bill {
            title: "Parking".into(),
            payer: 1,
            total: "9".into(),
            participants: vec![0],
            custom: None,
            purchases: BTreeMap::new(),
        })
        .unwrap();
        let record = || Action::RecordRepayment {
            from: 0,
            to: 1,
            amount: "9".into(),
        };
        trip.apply(record()).unwrap();
        assert!(
            trip.apply(Action::ReviewRepayment {
                id: 0,
                reviewer: Some(1),
                confirm: true
            })
            .is_err()
        );
        trip.apply(Action::ReviewRepayment {
            id: 0,
            reviewer: Some(0),
            confirm: false,
        })
        .unwrap();
        assert_eq!(trip.balances()[&(0, 1)], 900);
        trip.apply(record()).unwrap();
        trip.apply(Action::ReviewRepayment {
            id: 1,
            reviewer: Some(0),
            confirm: true,
        })
        .unwrap();
        assert!(!trip.balances().contains_key(&(0, 1)));
    }

    #[test]
    fn account_removal_transfers_ownership_without_changing_balances() {
        let mut trip = sample();
        let before = trip.balances();
        assert!(trip.remove_account_holder(0));
        assert_eq!(trip.owner, 2);
        assert_eq!(trip.people[0], "Former traveler 1");
        assert_eq!(trip.balances(), before);
        assert!(!trip.remove_account_holder(2));
    }

    #[test]
    fn profiles_stay_private_to_trip_members_and_retired_profiles_cannot_be_restored() {
        let mut trip = sample();
        let edit = |age: &str| Action::UpdateProfile {
            id: 2,
            name: "Luiza".into(),
            permission: true,
            profile: ProfileInput {
                age: Some(age.into()),
                ..Default::default()
            },
        };
        assert!(trip.apply_as(edit("31"), 0).is_err());
        trip.apply_as(edit("31"), 2).unwrap();
        assert!(trip.apply_as(edit("126"), 2).is_err());
        assert_eq!(trip.traveler_profiles(Some(0))[2]["age"], 31);
        assert_eq!(trip.traveler_profiles(Some(0))[2]["editable"], false);
        trip.remove_account_holder(2);
        assert!(trip.traveler_profiles(Some(0))[2]["age"].is_null());
        assert!(trip.apply_as(edit("31"), 0).is_err());
    }

    #[test]
    fn companion_permissions_are_required_for_account_holders() {
        let mut trip = Trip::new("Trip".into(), "Creator".into()).unwrap();
        let companion = |permission| Action::AddPerson {
            name: "Companion".into(),
            permission,
            profile: ProfileInput::default(),
        };
        assert!(trip.apply_as(companion(false), 0).is_err());
        trip.apply_as(companion(true), 0).unwrap();
        assert_eq!(trip.people[1], "Companion");
        assert!(trip.companion_permissions.contains_key(&1));
    }

    #[test]
    fn authentication_overrides_any_submitted_reviewer() {
        let mut trip = sample();
        trip.apply_as(
            Action::RecordRepayment {
                from: 0,
                to: 2,
                amount: "12".into(),
            },
            0,
        )
        .unwrap();
        let forged = || Action::ReviewRepayment {
            id: 0,
            reviewer: Some(2),
            confirm: true,
        };
        assert!(trip.apply_as(forged(), 0).is_err());
        assert!(trip.apply_as(forged(), 1).is_err());
        assert_eq!(trip.balances()[&(0, 2)], 2000);
        trip.apply_as(
            Action::ReviewRepayment {
                id: 0,
                reviewer: None,
                confirm: true,
            },
            2,
        )
        .unwrap();
        assert_eq!(trip.balances()[&(0, 2)], 800);
        assert!(
            trip.apply_as(
                Action::RecordRepayment {
                    from: 0,
                    to: 2,
                    amount: "5".into()
                },
                2
            )
            .is_err()
        );
    }

    #[test]
    fn equal_split_accounts_for_every_cent() {
        let mut trip = sample();
        trip.apply(Action::Bill {
            title: "Tolls".into(),
            payer: 0,
            total: "1.00".into(),
            participants: vec![2, 1, 0, 0],
            custom: None,
            purchases: BTreeMap::new(),
        })
        .unwrap();
        assert_eq!(
            trip.bills.last().unwrap().shares,
            BTreeMap::from([(0, 34), (1, 33), (2, 33)])
        );
    }

    #[test]
    fn shopper_can_check_an_item_before_recording_a_receipt() {
        let mut trip = sample();
        trip.apply(Action::AddShoppingItem {
            title: "Water".into(),
            quantity: 3,
        })
        .unwrap();
        trip.apply(Action::SetShoppingChecked {
            id: 0,
            checked: true,
        })
        .unwrap();
        assert_eq!(trip.view()["shopping"][0]["checked"], true);
        assert_eq!(trip.view()["shopping"][0]["purchased"], 0);
        assert_eq!(trip.view()["shopping"][0]["remaining"], 3);
        trip.apply(Action::SetShoppingChecked {
            id: 0,
            checked: false,
        })
        .unwrap();
        assert_eq!(trip.view()["shopping"][0]["checked"], false);
    }

    #[test]
    fn signed_in_traveler_can_claim_part_of_a_bill_without_assigning_someone_else() {
        let mut trip = sample();
        let claim = |amount: &str| Action::ClaimOpenBill {
            id: 0,
            person: Some(1),
            amount: amount.into(),
        };
        trip.apply_as(claim("10,00"), 0).unwrap();
        assert_eq!(trip.bills[0].shares.get(&0), Some(&3000));
        assert_eq!(trip.bills[0].shares.get(&1), Some(&1500));
        assert_eq!(trip.view()["open"], "R$ 5,00");
        assert!(trip.apply_as(claim("5,01"), 0).is_err());
        trip.apply_as(claim("5"), 0).unwrap();
        assert_eq!(trip.view()["bills"][0]["warning"], false);
        assert_eq!(trip.balances()[&(0, 2)], 3500);
    }

    #[test]
    fn json_bill_action_accepts_custom_amounts_and_shopping_quantities() {
        let mut trip = sample();
        trip.apply(Action::AddShoppingItem {
            title: "Water".into(),
            quantity: 3,
        })
        .unwrap();
        let action = serde_json::from_str(
            r#"{
            "action":"bill","title":"Water receipt","payer":2,"total":"50",
            "participants":[0,1],"custom":{"0":"20","1":"15"},"purchases":{"0":2}
        }"#,
        )
        .unwrap();
        trip.apply(action).unwrap();
        assert_eq!(trip.bills.last().unwrap().open(), 1500);
        assert_eq!(trip.shopping[0].purchased, 2);
    }

    #[test]
    fn partial_checkout_tracks_quantity_and_rejects_overbuying() {
        let mut trip = sample();
        trip.apply(Action::AddShoppingItem {
            title: "Water".into(),
            quantity: 3,
        })
        .unwrap();
        let checkout = || Action::Bill {
            title: "Water".into(),
            payer: 0,
            total: "10".into(),
            participants: vec![1],
            custom: None,
            purchases: BTreeMap::from([(0, 2)]),
        };
        trip.apply(checkout()).unwrap();
        assert_eq!(trip.view()["shopping"][0]["remaining"], 1);
        assert!(trip.apply(checkout()).is_err());
        assert_eq!(trip.bills.len(), 2);
        assert_eq!(trip.view()["shopping"][0]["purchased"], 2);
    }

    #[test]
    fn scheduled_stop_reuses_saved_pin_and_returns_to_the_selected_hotel() {
        let mut trip = sample();
        trip.stops.clear();
        for (title, address, kind, latitude, longitude) in [
            (
                "Historic center",
                "Paraty old town",
                PlaceKind::Other,
                "-23.2198",
                "-44.7131",
            ),
            (
                "Pousada",
                "Jabaquara beach",
                PlaceKind::Hotel,
                "-23.2067",
                "-44.7190",
            ),
        ] {
            trip.apply(Action::SavePlace {
                title: title.into(),
                address: address.into(),
                kind,
                latitude: Some(latitude.into()),
                longitude: Some(longitude.into()),
            })
            .unwrap();
        }
        assert!(trip.apply(Action::SetHotel { place: Some(0) }).is_err());
        trip.apply(Action::SetHotel { place: Some(1) }).unwrap();
        trip.apply(Action::AddStop {
            title: "Afternoon walk".into(),
            place: String::new(),
            saved_place: Some(0),
            tag: "Explore".into(),
            timezone: "America/Sao_Paulo".into(),
            time: Some("2027-02-19T14:00".into()),
            return_to_hotel: Some("on".into()),
            latitude: None,
            longitude: None,
        })
        .unwrap();
        assert_eq!(trip.stops[0].place, "Paraty old town");
        assert_eq!(
            trip.stops[0].saved_place_name.as_deref(),
            Some("Historic center")
        );
        assert_eq!(trip.stops[0].pin.unwrap().latitude, -23.2198);
        let view = trip.view();
        let route = &view["routes"]["days"]["2027-02-19"];
        assert_eq!(route["return_place"]["title"], "Pousada");
        assert_eq!(route["sample_km"], 2.8);
        assert_eq!(route["map"]["features"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn grouping_uses_each_stops_local_date() {
        let mut trip = sample();
        trip.apply(Action::AddStop {
            title: "Late stop".into(),
            place: "Rio Branco, AC".into(),
            saved_place: None,
            tag: "Explore".into(),
            timezone: "America/Rio_Branco".into(),
            time: Some("2027-02-18T23:45".into()),
            return_to_hotel: None,
            latitude: None,
            longitude: None,
        })
        .unwrap();
        let view = trip.view();
        assert_eq!(view["days"]["2027-02-18"][0]["local"], "2027-02-18T23:45");
        assert_eq!(
            view["days"]["2027-02-18"][0]["stop"]["start"],
            "2027-02-19T04:45:00Z"
        );
    }
}
