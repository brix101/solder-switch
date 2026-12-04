/** Props that `HandleInertiaRequests::share` sends with every page. */
export interface SharedProps {
    name: string;
    loggedIn: boolean;
    user: { name: string; email: string; emailVerified: boolean; isAdmin: boolean } | null;
    status: string | null;
    cart: CartSummary;
    [key: string]: unknown;
}

/** Matches the `Product` model in `src/models/product.rs`. */
export interface Product {
    id: number;
    name: string;
    slug: string;
    description: string;
    /** Whole cents: 12999 is $129.99. */
    price: number;
    stock: number;
    published: boolean;
    /** Shown first on the home page and in suggestions. */
    featured: boolean;
    /** The main photo's public URL, from Rust, so it's right for local storage and S3/R2 alike. */
    photo_url: string | null;
    created_at: string;
    updated_at: string;
}

/** One-time messages from `inertia::flash`, shown on the next page. */
export interface FlashData {
    success?: string;
    error?: string;
    /** The name of the product just added to the cart; opens the cart drawer. */
    cartAdded?: string;
}

/** Matches `CartLine` in `src/models/cart.rs`. */
export interface CartLine {
    product: Product;
    quantity: number;
    /** `price × quantity`, in cents. */
    line_total: number;
}

/** Matches `CartSummary` in `src/models/cart.rs`: shared with every page as `cart`. */
export interface CartSummary {
    lines: CartLine[];
    count: number;
    /** In cents, before the discount. */
    subtotal: number;
    discount: AppliedDiscount | null;
    /** In cents: the flat shipping rate, or 0 for an empty cart. */
    shipping: number;
    /** In cents: what the customer pays, shipping included. */
    total: number;
}

/** Matches `AppliedDiscount` in `src/models/cart.rs`. */
export interface AppliedDiscount {
    code: string;
    /** Such as "10% off". */
    label: string;
    /** Cents taken off the subtotal. */
    amount: number;
}

/** Matches `OrderStatus` in `src/models/order.rs`. */
export type OrderStatus = 'pending' | 'paid' | 'shipped' | 'delivered' | 'cancelled';

/** Matches `Order` in `src/models/order.rs`. */
export interface Order {
    id: number;
    status: OrderStatus;
    email: string | null;
    /** In cents, after the discount, with shipping. */
    total: number;
    discount_code: string | null;
    /** Cents taken off by `discount_code`. */
    discount: number;
    /** In cents. */
    shipping_fee: number;
    /** Saved when the payment arrives, so pending orders have none. */
    shipping_address: ShippingAddress | null;
    paid_at: string | null;
    tracking_number: string | null;
    shipped_at: string | null;
    created_at: string;
}

/** Matches `ShippingAddress` in `src/models/order.rs`. */
export interface ShippingAddress {
    name: string;
    line1: string;
    line2: string | null;
    city: string;
    state: string;
    postal_code: string;
    /** Two-letter code, such as `US`. */
    country: string;
}

/** Matches `OrderItem` in `src/models/order.rs`: a copy of the product as it was bought. */
export interface OrderItem {
    id: number;
    product_id: number | null;
    name: string;
    /** In cents. */
    price: number;
    quantity: number;
}

/** A sign-in provider on the Settings page, and whether this account has it linked. */
export interface Connection {
    provider: string;
    name: string;
    connected: boolean;
}

/** Matches `ReviewView` in `src/models/review.rs`. */
export interface Review {
    id: number;
    /** Such as "Ada L.". */
    author: string;
    /** 1 to 5. */
    rating: number;
    body: string;
    created_at: string;
}

/** Matches `RatingSummary` in `src/models/review.rs`. */
export interface RatingSummary {
    /** Such as 4.3; `null` with no reviews. */
    average: number | null;
    count: number;
}

/** Matches `PhotoView` in `src/models/product.rs`: one of a product's photos, main photo first. */
export interface ProductPhoto {
    id: number;
    /** The large copy (1600 px), for the product page and zoom. */
    url: string;
    /** The small copy (800 px), for thumbnails. Both are the original until resizing has run. */
    thumb_url: string;
}

/** A row of the admin's customers list. */
export interface CustomerRow {
    id: number;
    name: string;
    email: string;
    verified: boolean;
    is_admin: boolean;
    /** Signs in with Google. */
    google: boolean;
    /** Paid, shipped or delivered orders. */
    orders: number;
    /** Those orders' total, in cents. */
    spent: number;
    created_at: string;
}

export interface Customer {
    id: number;
    name: string;
    email: string;
    email_verified_at: string | null;
    is_admin: boolean;
    created_at: string;
}

export interface Spending {
    orders: number;
    spent: number;
}

export interface CustomerReview {
    id: number;
    rating: number;
    body: string;
    /** Null if the product was deleted. */
    product_name: string | null;
    product_slug: string | null;
    created_at: string;
}
