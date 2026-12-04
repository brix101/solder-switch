/** Props that `HandleInertiaRequests::share` sends with every page. */
export interface SharedProps {
    name: string;
    loggedIn: boolean;
    user: { name: string; email: string } | null;
    status: string | null;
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
    /** Where the photo is stored on the photos disk, such as `products/3f9c.jpg`. */
    photo_path: string | null;
    /** The photo's public URL, from Rust, so it's right for local storage and S3/R2 alike. */
    photo_url: string | null;
    created_at: string;
    updated_at: string;
}

/** One-time messages from `inertia::flash`, shown on the next page. */
export interface FlashData {
    success?: string;
}
