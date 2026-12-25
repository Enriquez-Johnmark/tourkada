import { SitePage } from '@/components/site-page';
import { photoSources } from '@/lib/pictures';
import type { Photo } from '@/types';

interface Props {
    certificate: Photo;
    /** The name that the company is registered with. */
    tax_name: string | null;
    accreditation: string | null;
}

export default function Registration({ certificate, tax_name, accreditation }: Props) {
    return (
        <SitePage title="Our registration" intro="Before you pay someone online, check who they are. This is us.">
            <div className="mx-auto grid max-w-7xl gap-10 px-5 pt-10 text-lg sm:px-8 lg:grid-cols-[minmax(0,40rem)_minmax(0,20rem)] lg:justify-between lg:gap-16">
                <img
                    {...photoSources(certificate)}
                    sizes="(min-width: 1024px) 40rem, 92vw"
                    alt={`${certificate.description}${tax_name ? ` of ${tax_name}` : ''}`}
                    className="w-full rounded-3xl border border-(--brand-line)"
                />
                <div className="grid content-start gap-6">
                    <dl className="grid gap-6 empty:hidden">
                        {tax_name && (
                            <div>
                                <dt className="text-base text-muted-foreground">Registered name</dt>
                                <dd className="font-bold break-words">{tax_name}</dd>
                            </div>
                        )}
                        {accreditation && (
                            <div>
                                <dt className="text-base text-muted-foreground">DOT accreditation</dt>
                                <dd className="font-bold break-words">{accreditation}</dd>
                            </div>
                        )}
                    </dl>
                    <p className="max-w-prose text-base text-muted-foreground">
                        The certificate is from the Bureau of Internal Revenue, the tax office of the Philippines.
                    </p>
                </div>
            </div>
        </SitePage>
    );
}
