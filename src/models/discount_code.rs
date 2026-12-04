use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::time::Timestamp;
use laravel::time::civil::Date;
use serde::{Deserialize, Serialize};

/// Stripe won't take a payment below 50 cents, so a discount never brings the total under it.
pub const MINIMUM_CHARGE: i64 = 50;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum DiscountKind {
    #[default]
    Percent,
    Fixed,
}

#[model]
pub struct DiscountCode {
    pub id: i64,
    pub code: String,
    pub kind: DiscountKind,
    /// A percentage (1 to 100) for `Percent`, whole cents for `Fixed`.
    pub value: i32,
    /// The last day the code works (UTC). `None` never expires.
    pub expires_on: Option<Date>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl DiscountCode {
    /// The code a customer typed, if it exists and hasn't expired. Case doesn't matter.
    pub async fn find_usable(code: &str) -> laravel::Result<Option<Self>> {
        DiscountCode::first_where(
            DiscountCode::code.eq(code.trim().to_uppercase())
                & (DiscountCode::expires_on.is_null() | DiscountCode::expires_on.ge(laravel::now().date())),
        )
        .await
    }

    /// The cents this code takes off `subtotal`.
    pub fn amount_off(&self, subtotal: i64) -> i64 {
        self.kind.amount_off(self.value, subtotal)
    }

    /// How the discount reads to a customer, such as "10% off" or "$15.00 off".
    pub fn label(&self) -> String {
        self.kind.label(self.value)
    }
}

impl DiscountKind {
    /// The cents `value` takes off `subtotal`, leaving at least Stripe's minimum charge.
    pub fn amount_off(self, value: i32, subtotal: i64) -> i64 {
        let wanted = match self {
            // Rounded down, so the customer never gets more than the percentage.
            DiscountKind::Percent => subtotal * i64::from(value.clamp(0, 100)) / 100,
            DiscountKind::Fixed => i64::from(value.max(0)),
        };
        wanted.min(subtotal - MINIMUM_CHARGE).max(0)
    }

    pub fn label(self, value: i32) -> String {
        match self {
            DiscountKind::Percent => format!("{value}% off"),
            DiscountKind::Fixed => format!("{} off", crate::mail::money(i64::from(value))),
        }
    }
}

#[factory(DiscountCode)]
pub struct DiscountCodeFactory;

impl DiscountCodeFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<DiscountCode> {
        create!(DiscountCode {
            code: fake.unique().slug().to_uppercase(),
            kind: DiscountKind::Percent,
            value: 10,
        })
    }

    pub fn percent(self, value: i32) -> Self {
        self.state(move |code, _| code.kind(DiscountKind::Percent).value(value))
    }

    pub fn fixed(self, cents: i32) -> Self {
        self.state(move |code, _| code.kind(DiscountKind::Fixed).value(cents))
    }
}

#[cfg(test)]
mod tests {
    use super::DiscountKind::{Fixed, Percent};

    #[test]
    fn percent_rounds_down() {
        assert_eq!(Percent.amount_off(15, 9_999), 1_499);
    }

    #[test]
    fn fixed_takes_off_the_amount() {
        assert_eq!(Fixed.amount_off(1_500, 20_000), 1_500);
    }

    #[test]
    fn the_total_never_drops_below_stripes_minimum() {
        assert_eq!(Fixed.amount_off(5_000, 3_000), 2_950);
        assert_eq!(Percent.amount_off(100, 10_000), 9_950);
        assert_eq!(Fixed.amount_off(500, 40), 0);
    }

    #[test]
    fn labels_read_naturally() {
        assert_eq!(Percent.label(10), "10% off");
        assert_eq!(Fixed.label(1_500), "$15.00 off");
    }
}
