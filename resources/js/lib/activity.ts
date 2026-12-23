export type ActivityLevel = 'easy' | 'light' | 'moderate' | 'active' | 'hard';

/** How much of their body a trip asks of guests, from least to most. `ActivityLevel` in Rust lists the same. */
export const activityLevels: { id: ActivityLevel; name: string; description: string }[] = [
    { id: 'easy', name: 'Easy', description: 'Mostly sitting, with short walks on flat ground.' },
    { id: 'light', name: 'Light', description: 'Some walking or time in the water, with plenty of rest between.' },
    {
        id: 'moderate',
        name: 'Moderate',
        description: 'A few hours of walking or swimming a day, with some steps or slopes.',
    },
    {
        id: 'active',
        name: 'Active',
        description: 'Most of the day on your feet or in the water, with steep or rough parts.',
    },
    { id: 'hard', name: 'Hard', description: 'Long, tough days. For people who train often.' },
];

/** Its name, what it means and its place among the five. */
export function describeActivity(level: ActivityLevel) {
    const index = activityLevels.findIndex(({ id }) => id === level);

    return { ...activityLevels[index]!, step: index + 1 };
}
