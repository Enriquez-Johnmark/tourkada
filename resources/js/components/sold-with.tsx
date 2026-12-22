import { FeeList } from '@/components/fee-table';
import { Section } from '@/components/form-section';
import { formatPesos } from '@/lib/format';
import type { Booking } from '@/types';

type Terms = Pick<Booking, 'booking_terms' | 'cancellation_policy' | 'cancellation_fees' | 'non_refundable_centavos'>;

/** The fees and terms a booking keeps from the day it was made. */
export function SoldWith({ booking }: { booking: Terms }) {
    return (
        <Section title="Sold with">
            <div className="grid gap-2">
                <h3 className="text-sm font-medium">Cancellation fees</h3>
                <FeeList steps={booking.cancellation_fees} />
                {booking.non_refundable_centavos > 0 && (
                    <p className="text-sm text-muted-foreground">
                        At least {formatPesos(booking.non_refundable_centavos)} for each guest.
                    </p>
                )}
            </div>
            <LongText title="Booking terms" text={booking.booking_terms} />
            <LongText title="Cancellation policy" text={booking.cancellation_policy} />
        </Section>
    );
}

function LongText({ title, text }: { title: string; text: string | null }) {
    return text ? (
        <details className="text-sm">
            <summary className="w-fit cursor-pointer py-1 hover:underline">{title}</summary>
            <p className="mt-2 break-words whitespace-pre-wrap text-muted-foreground">{text}</p>
        </details>
    ) : null;
}
