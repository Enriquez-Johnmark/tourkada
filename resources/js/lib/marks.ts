import { router } from '@inertiajs/react';
import { useEffect, useSyncExternalStore } from 'react';
import { formatPesos, plural } from '@/lib/format';
import type { Mark } from '@/types';

/**
 * Who arrived and what they paid, as written on this phone. Everything is written here first and sent right after, so it
 * survives a place without a signal, a closed browser and an empty battery. It holds numbers and no names.
 */
interface PhoneMark {
    user_id: number;
    guest_id: number;
    mark: Mark | null;
    made_at: number;
}

interface PhoneCash {
    user_id: number;
    booking_id: number;
    amount_centavos: number;
    /** The server counts a key once, so sending it twice is fine. */
    key: string;
    made_at: number;
}

type Entry = PhoneMark | PhoneCash;

const isCash = (entry: Entry): entry is PhoneCash => 'booking_id' in entry;
const isMark = (entry: Entry): entry is PhoneMark => 'guest_id' in entry;

const KEY = 'tourkada.marks';
const TRY_AGAIN_AFTER = 20_000;
const GIVE_UP_AFTER = 15_000;
/** A phone says that it is online a moment before anything gets through. */
const SIGNAL_SETTLES_AFTER = 2_000;

interface Marks {
    waiting: Entry[];
    /** Sent, but the page doesn't show it yet. */
    sent: Entry[];
    /** Why a guest's mark doesn't count. */
    refused: Record<number, string>;
    /** Why the server refused the cash of a booking. */
    refusedCash: Record<number, string>;
    /** The last try failed. */
    isStuck: boolean;
    /** Somebody has to sign in first. */
    isSignedOut: boolean;
}

const EMPTY: Marks = { waiting: [], sent: [], refused: {}, refusedCash: {}, isStuck: false, isSignedOut: false };
let marks: Marks | null = null;
const listeners = new Set<() => void>();

function read(): Marks {
    if (marks === null) {
        let waiting: Entry[] = [];

        try {
            waiting = JSON.parse(localStorage.getItem(KEY) ?? '[]') as Entry[];
        } catch {
            // Without storage, the marks last as long as the page...
        }

        marks = { ...EMPTY, waiting };
    }

    return marks;
}

function change(next: Partial<Marks>) {
    marks = { ...read(), ...next };

    if (next.waiting) {
        try {
            localStorage.setItem(KEY, JSON.stringify(next.waiting));
        } catch {
            // As above.
        }
    }

    listeners.forEach((listener) => listener());
}

/** The marks of this person that the server may not have yet, and a way to add one. */
export function useMarks(userId: number) {
    const { waiting, sent, refused, refusedCash, isStuck, isSignedOut } = useSyncExternalStore(
        (listener) => {
            listeners.add(listener);

            return () => listeners.delete(listener);
        },
        read,
        () => EMPTY,
    );
    const mine = waiting.filter((entry) => entry.user_id === userId);
    const known = [...sent, ...mine];
    const cash = mine.filter(isCash).length;
    const marked = mine.length - cash;

    useEffect(() => keepTrying(userId), [userId]);

    return {
        waiting: mine.length,
        /** What waits, such as "2 marks and 1 payment". */
        waitingText: [marked > 0 && plural(marked, 'mark'), cash > 0 && plural(cash, 'payment')]
            .filter(Boolean)
            .join(' and '),
        isStuck,
        isSignedOut,
        refused,
        refusedCash,
        /** What this phone knows better than the page, if anything. */
        of: (guestId: number) => known.filter(isMark).findLast((mark) => mark.guest_id === guestId),
        /** Cash for a booking that the page doesn't count yet. */
        cashFor: (bookingId: number) =>
            known
                .filter(isCash)
                .filter((entry) => entry.booking_id === bookingId)
                .reduce((sum, entry) => sum + entry.amount_centavos, 0),
        /** Say why a guest can't be marked, without asking the server. */
        refuse: (guestId: number, reason: string) => change({ refused: { ...read().refused, [guestId]: reason } }),
        add: (guest_id: number, mark: Mark | null) => {
            const { [guest_id]: _, ...others } = read().refused;
            change({
                waiting: [...read().waiting, { user_id: userId, guest_id, mark, made_at: Date.now() }],
                refused: others,
            });
            void sendMarks(userId);
        },
        addCash: (booking_id: number, amount_centavos: number) => {
            const { [booking_id]: _, ...others } = read().refusedCash;
            change({
                waiting: [
                    ...read().waiting,
                    { user_id: userId, booking_id, amount_centavos, key: newKey(), made_at: Date.now() },
                ],
                // A guest who couldn't join before may do so now...
                refused: {},
                refusedCash: others,
            });
            void sendMarks(userId);
        },
        send: () => void sendMarks(userId),
    };
}

/** Also works on an address without HTTPS, where a browser has no `randomUUID`. */
function newKey(): string {
    return Array.from(crypto.getRandomValues(new Uint8Array(16)), (byte) => byte.toString(16).padStart(2, '0')).join(
        '',
    );
}

let users = 0;
let stop = () => {};

/** Every guest on the page asks for this, and one timer does it. */
function keepTrying(userId: number) {
    const send = () => void sendMarks(userId);

    if (users++ === 0) {
        const timer = setInterval(send, TRY_AGAIN_AFTER);
        const sendWhenBack = () => {
            send();
            setTimeout(send, SIGNAL_SETTLES_AFTER);
        };
        window.addEventListener('online', sendWhenBack);
        stop = () => {
            clearInterval(timer);
            window.removeEventListener('online', sendWhenBack);
        };
        send();
    }

    return () => {
        if (--users === 0) {
            stop();
        }
    };
}

let isSending = false;
/** Someone asked while a try was going on, which may be failing without a signal. */
let isWantedAgain = false;

/** Send what waits, oldest first. The server ignores a mark it has already, so sending one twice is fine. */
async function sendMarks(userId: number): Promise<void> {
    if (isSending) {
        isWantedAgain = true;

        return;
    }

    isSending = true;

    try {
        // Two tabs share the list...
        await (navigator.locks ? navigator.locks.request(KEY, () => sendAll(userId)) : sendAll(userId));
    } finally {
        isSending = false;
    }

    if (isWantedAgain) {
        isWantedAgain = false;
        await sendMarks(userId);
    }
}

async function sendAll(userId: number): Promise<void> {
    let hasSent = false;

    for (;;) {
        const next = read().waiting.find((entry) => entry.user_id === userId);

        if (!next) {
            break;
        }

        const answer = await send(next);

        if (answer === 'no_signal' || answer === 'signed_out') {
            change({ isStuck: true, isSignedOut: answer === 'signed_out' });

            return;
        }

        const waiting = read().waiting.filter((entry) => entry !== next);

        if (answer === 'saved') {
            change({ waiting, sent: [...read().sent, next] });
        } else if (isCash(next)) {
            change({ waiting, refusedCash: { ...read().refusedCash, [next.booking_id]: answer.refused } });
        } else {
            change({ waiting, refused: { ...read().refused, [next.guest_id]: answer.refused } });
        }

        hasSent = true;
    }

    change({ isStuck: false, isSignedOut: false });

    if (hasSent) {
        // The page still has the old marks, so ours stand in until it has the new ones...
        const done = read().sent;
        router.reload({
            onSuccess: () => change({ sent: read().sent.filter((entry) => !done.includes(entry)) }),
        });
    }
}

async function send(entry: Entry) {
    // How long ago, because the clock of a phone can be wrong...
    const ago = Math.max(0, Date.now() - entry.made_at);

    return isCash(entry)
        ? ask(
              'POST',
              `/bookings/${entry.booking_id}/cash`,
              { amount_centavos: entry.amount_centavos, key: entry.key, ago },
              `Not saved. Tell the office that you took ${formatPesos(entry.amount_centavos)}.`,
          )
        : ask(
              'PUT',
              `/guests/${entry.guest_id}/check-in`,
              { mark: entry.mark, ago },
              'Not saved. You can’t check this guest in any more.',
          );
}

async function ask(method: string, path: string, body: object, refusal: string) {
    const token = document.cookie.match(/(?:^|; )XSRF-TOKEN=([^;]*)/)?.[1];
    let response: Response;

    try {
        response = await fetch(path, {
            method,
            headers: {
                accept: 'application/json',
                'content-type': 'application/json',
                ...(token && { 'x-xsrf-token': decodeURIComponent(token) }),
            },
            body: JSON.stringify(body),
            redirect: 'manual',
            signal: AbortSignal.timeout(GIVE_UP_AFTER),
        });
    } catch {
        return 'no_signal' as const;
    }

    if (response.ok || response.type === 'opaqueredirect') {
        return 'saved' as const;
    }

    if (response.status === 401 || response.status === 419) {
        return 'signed_out' as const;
    }

    if (response.status >= 500 || response.status === 429 || response.status === 408) {
        return 'no_signal' as const;
    }

    const answer = (await response.json().catch(() => null)) as { errors?: Record<string, string[]> } | null;

    return { refused: Object.values(answer?.errors ?? {})[0]?.[0] ?? refusal };
}
