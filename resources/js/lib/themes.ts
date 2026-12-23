export type ThemeName = 'island' | 'lagoon' | 'fiesta' | 'heritage';

interface Theme {
    id: ThemeName;
    name: string;
    description: string;
    /** Colors that suit it, with a name to read aloud. White text is easy to read on each. */
    colors: [name: string, color: string][];
}

/** The looks of a booking site. `resources/css/app.css` draws them, and `Theme` in `src/models/company.rs` lists them. */
export const themes: Theme[] = [
    {
        id: 'island',
        name: 'Island',
        description: 'Clean and modern, with round corners and wide headings.',
        colors: [
            ['Deep teal', '#0f5c63'],
            ['Brick red', '#9b2c1f'],
            ['Ocean blue', '#1d4f91'],
            ['Palm green', '#2f6b3a'],
        ],
    },
    {
        id: 'lagoon',
        name: 'Lagoon',
        description:
            'Friendly and bright, like a postcard. Trips on white cards, touches of mango yellow, and place names by hand.',
        colors: [
            ['Lagoon teal', '#07656d'],
            ['Reef blue', '#0b5f94'],
            ['Coconut green', '#1f6b45'],
            ['Dragon fruit', '#a3195b'],
        ],
    },
    {
        id: 'fiesta',
        name: 'Fiesta',
        description: 'Loud and quick, with narrow, heavy headings. For diving, surfing and adventure.',
        colors: [
            ['Chili red', '#c81e1e'],
            ['Jeepney blue', '#1d3fc4'],
            ['Orchid purple', '#86198f'],
            ['Jungle green', '#15703a'],
        ],
    },
    {
        id: 'heritage',
        name: 'Heritage',
        description: 'Calm and classic, with book letters and square corners. For culture, food and quiet stays.',
        colors: [
            ['Wine red', '#6b2737'],
            ['Navy', '#1f3a5f'],
            ['Moss green', '#3f5b3a'],
            ['Narra brown', '#6b4a2b'],
        ],
    },
];
