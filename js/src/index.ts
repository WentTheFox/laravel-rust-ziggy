/** What the server shares: `Routes` of laravel-rust-ziggy, serialized. */
export interface RoutesSource {
    /** The application's URL, put in front of the path by `route(name, params, true)`. */
    url?: string;
    routes: Record<string, { uris: string[]; methods: string[] }>;
}

/**
 * Opt in to checked names and parameters by including the declaration the server generates (`Routes::declaration()`):
 *
 *     declare module '@went.tf/laravel-rust-ziggy' {
 *         interface Register {
 *             routes: { 'users.show': { user: string | number } };
 *         }
 *     }
 *
 * `route()` then only accepts those names, with the parameters of their URIs.
 */
// eslint-disable-next-line @typescript-eslint/no-empty-object-type -- extended by the app through declaration merging
export interface Register {}

type Registered = Register extends { routes: infer R } ? R : never;

/** Any string until the app registers its routes, then only their names. */
export type RouteName = [Registered] extends [never] ? string : keyof Registered & string;

export type ParamValue = string | number | boolean | null | undefined;

/** Parameters that are not placeholders of the URI become the query string, so any extra key is allowed. */
export type Query = Record<string, ParamValue | ParamValue[]>;

/** The parameters of a route, loosely typed until the app registers its routes. */
export type RouteParams<N extends string> = [Registered] extends [never]
    ? Query
    : N extends keyof Registered
      ? Registered[N] & Query
      : never;

export interface RouteFunction {
    <N extends RouteName>(
        name: N,
        ...rest: {} extends RouteParams<N> ? [params?: RouteParams<N>, absolute?: boolean] : [params: RouteParams<N>, absolute?: boolean]
    ): string;
}

interface Placeholder {
    name: string;
    optional: boolean;
    wildcard: boolean;
}

const placeholders = /\{(\*?)([^}?:]+)(?::[^}?]+)?(\?)?\}/g;

function parse(uri: string): Placeholder[] {
    return [...uri.matchAll(placeholders)].map((match) => ({
        name: match[2] as string,
        optional: match[3] === '?',
        wildcard: match[1] === '*',
    }));
}

const present = (value: ParamValue | ParamValue[] | undefined): boolean => value !== undefined && value !== null && value !== '';

/** A URI whose required placeholders all have a value, preferring the one that uses the most of the given parameters. */
function pick(name: string, uris: string[], params: Query): string {
    let best: { uri: string; used: number } | undefined;

    for (const uri of uris) {
        const wanted = parse(uri);
        if (wanted.some((placeholder) => !placeholder.optional && !present(params[placeholder.name]))) {
            continue;
        }
        const used = wanted.filter((placeholder) => present(params[placeholder.name])).length;
        if (!best || used > best.used) {
            best = { uri, used };
        }
    }

    if (!best) {
        const missing = uris.map((uri) => `${uri} needs ${parse(uri).filter((p) => !p.optional).map((p) => p.name).join(', ')}`);
        throw new Error(`route '${name}' is missing parameters: ${missing.join('; ')}`);
    }

    return best.uri;
}

function encode(value: ParamValue | ParamValue[], wildcard: boolean): string {
    const text = String(value);

    return wildcard ? text.split('/').map(encodeURIComponent).join('/') : encodeURIComponent(text);
}

function queryString(query: Query): string {
    const search = new URLSearchParams();

    for (const [key, value] of Object.entries(query)) {
        for (const item of Array.isArray(value) ? value : [value]) {
            if (present(item)) {
                search.append(Array.isArray(value) ? `${key}[]` : key, String(item));
            }
        }
    }
    const text = search.toString();

    return text ? `?${text}` : '';
}

/**
 * Builds `route(name, params?, absolute?)` around a source of the shared routes. `useSource` runs when `route` is called, so it
 * follows whatever the page currently shares.
 *
 * Parameters that fill a placeholder go in the path (`{user}`, `{year?}`, `{post:slug}`, `{*path}`); the rest become the query
 * string. A name that several URIs share (`/legal` and `/{language}/legal`) uses the one the parameters satisfy.
 */
export function createRoute(useSource: () => RoutesSource): RouteFunction {
    return ((name: string, params: Query = {}, absolute = false): string => {
        const source = useSource();
        const entry = source.routes[name];
        if (!entry) {
            throw new Error(`route '${name}' does not exist`);
        }

        const uri = pick(name, entry.uris, params);
        const used = new Set<string>();
        let path = uri.replace(placeholders, (_whole, star: string, key: string, _optional, _offset) => {
            const value = params[key];
            used.add(key);

            return present(value) ? encode(value as ParamValue, star === '*') : '';
        });
        // An unfilled optional placeholder leaves its slash behind
        path = path.replace(/\/{2,}/g, '/').replace(/(.)\/$/, '$1');

        const query: Query = {};
        for (const [key, value] of Object.entries(params)) {
            if (!used.has(key)) {
                query[key] = value;
            }
        }

        const base = absolute ? (source.url ?? '') : '';

        return `${base}${path}${queryString(query)}`;
    }) as RouteFunction;
}
