import { describe, expect, it } from 'vitest';

import archive from '../../../tests/fixtures/generated/actions/generate/archive';
import files from '../../../tests/fixtures/generated/actions/generate/files';
import home from '../../../tests/fixtures/generated/actions/generate/home';
import packages from '../../../tests/fixtures/generated/actions/generate/packages';
import posts from '../../../tests/fixtures/generated/actions/generate/posts';
import profiles from '../../../tests/fixtures/generated/actions/generate/profiles';
import teams from '../../../tests/fixtures/generated/actions/generate/teams';
import users from '../../../tests/fixtures/generated/actions/generate/users';
import calls from '../../../tests/fixtures/route-urls.json';

// The URLs the framework's `route!` built for the same routes and values, written by `tests/generate.rs`.
interface Call {
    action: string;
    args: string[] | Record<string, string> | null;
    url?: string;
    error?: string;
}

type Url = (args?: unknown, options?: unknown) => string;

const modules: Record<string, Record<string, { url: Url; definition: { uri: string } }>> = {
    archive,
    files,
    home,
    packages,
    posts,
    profiles,
    teams,
    users,
} as never;

function build({ action, args }: Call): string {
    const [module, name] = action.split('.');
    const { url, definition } = modules[module][name];
    const takesParameters = definition.uri.includes('{');
    if (args === null) {
        return url();
    }
    // A route without parameters takes named values only as its query string.
    return takesParameters ? url(args) : url({ query: args });
}

describe('the runtime builds the URLs `route!` builds', () => {
    it.each((calls as Call[]).map((call) => [`${call.action}(${JSON.stringify(call.args)})`, call] as const))(
        '%s',
        (_, call) => {
            if (call.error === undefined) {
                expect(build(call)).toBe(call.url);
            } else {
                expect(() => build(call)).toThrow();
            }
        },
    );
});
