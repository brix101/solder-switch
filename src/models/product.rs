use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

#[model(route_key = "slug")]
pub struct Product {
    pub id: i64,
    pub name: String,
    pub slug: String,
    pub description: String,
    /// Whole cents: 12999 is $129.99.
    pub price: i32,
    #[default]
    pub stock: i32,
    #[default]
    pub published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Product)]
pub struct ProductFactory;

impl ProductFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
        create!(Product {
            name: fake.words(2),
            slug: fake.unique().slug(),
            description: fake.paragraph(),
            price: fake.number(5_000..=40_000),
            stock: fake.number(0..=20),
        })
    }

    pub fn published(self) -> Self {
        self.state(|product, _| product.published(true))
    }

    pub fn out_of_stock(self) -> Self {
        self.state(|product, _| product.stock(0))
    }
}
