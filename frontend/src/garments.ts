import type { Category } from './model'

// None of these have a scale reference, so they are for style previews only and never get a
// fit verdict.
export interface TryOnGarment {
  id: string
  name: string
  alt: string
  category: Category
  // Photographer of a real garment. AI-generated samples have neither a photographer nor `own`, and
  // must stay labelled.
  photo?: { credit: string; source: string }
  // The team's own garment, photographed on a phone at home.
  own?: boolean
}

// The team's own polo, then real garments under the Unsplash licence. Backgrounds and brand
// labels were removed from every photo.
export const realGarments: TryOnGarment[] = [
  {
    id: 'navy-zip-polo',
    name: 'Navy Zip Polo',
    alt: 'Navy short-sleeve polo shirt with a silver half zip and a ribbed texture',
    category: 'top',
    own: true,
  },
  {
    id: 'collar-blouse',
    name: 'Cream scallop-collar blouse',
    alt: 'Cream long-sleeve blouse with a coral scalloped collar and cuffs',
    category: 'top',
    photo: { credit: 'Apree yanti', source: 'https://unsplash.com/photos/swqX3xIvhNU' },
  },
  {
    id: 'cream-sweater',
    name: 'Cropped mohair sweater',
    alt: 'Cream loose-knit cropped sweater with full sleeves',
    category: 'top',
    photo: { credit: 'Yuliia Pakhomova', source: 'https://unsplash.com/photos/nU5cyclcWuA' },
  },
  {
    id: 'floral-shirt',
    name: 'Pink floral shirt',
    alt: 'Short-sleeve button shirt with a pink and teal floral print',
    category: 'top',
    photo: { credit: 'Ema Lalita', source: 'https://unsplash.com/photos/5d0cgAl5BTk' },
  },
  {
    id: 'rust-jacket',
    name: 'Rust bomber jacket',
    alt: 'Rust-coloured zip bomber jacket with ribbed cuffs and hem',
    category: 'jacket',
    photo: { credit: 'Tobias Tullius', source: 'https://unsplash.com/photos/Fg15LdqpWrs' },
  },
]

// Made with an image model for variety. These are not real products.
export const generatedGarments: TryOnGarment[] = [
  {
    id: 'satin-blouse',
    name: 'Emerald satin blouse',
    alt: 'Emerald green satin blouse with full gathered sleeves',
    category: 'top',
  },
  {
    id: 'mustard-sweater',
    name: 'Mustard ribbed sweater',
    alt: 'Mustard yellow ribbed crew-neck sweater',
    category: 'top',
  },
  {
    id: 'denim-jacket',
    name: 'Cropped denim jacket',
    alt: 'Light blue cropped denim jacket with two chest pockets',
    category: 'jacket',
  },
  {
    id: 'check-shirt',
    name: 'Navy check shirt',
    alt: 'Navy and white checked long-sleeve button shirt',
    category: 'top',
  },
  {
    id: 'olive-polo',
    name: 'Olive polo shirt',
    alt: 'Olive green short-sleeve polo shirt with three buttons',
    category: 'top',
  },
]
export const tryOnGarments = [...realGarments, ...generatedGarments]
