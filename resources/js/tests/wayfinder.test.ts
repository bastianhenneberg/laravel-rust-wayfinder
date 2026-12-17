import { afterEach, describe, expect, it, vi } from 'vitest';

import { action } from '../wayfinder';

import { show as showArchive } from '../../../tests/fixtures/generated/actions/generate/archive';
import { show as showFile } from '../../../tests/fixtures/generated/actions/generate/files';
import { sagÜber } from '../../../tests/fixtures/generated/actions/generate/grüße';
import { show as showHome } from '../../../tests/fixtures/generated/actions/generate/home';
import { show as showPackage } from '../../../tests/fixtures/generated/actions/generate/packages';
import { show as showPost } from '../../../tests/fixtures/generated/actions/generate/posts';
import { optionsOnly } from '../../../tests/fixtures/generated/actions/generate/probes';
import { show as showProfile } from '../../../tests/fixtures/generated/actions/generate/profiles';
import { show as showMember } from '../../../tests/fixtures/generated/actions/generate/teams';
import users, { deleteMethod, index, show, update } from '../../../tests/fixtures/generated/actions/generate/users';

afterEach(() => {
    vi.unstubAllGlobals();
});

describe('an action', () => {
    it('links to the root as `/`', () => {
        expect(showHome()).toEqual({ url: '/', method: 'get' });
    });

    it('is the URL and main method of its route', () => {
        expect(index()).toEqual({ url: '/users', method: 'get' });
        expect(show(1)).toEqual({ url: '/users/1', method: 'get' });
        expect(update(1)).toEqual({ url: '/users/1', method: 'put' });
        expect(deleteMethod(1)).toEqual({ url: '/users/1', method: 'delete' });
    });

    it('has a function for each of its methods, and its URL alone', () => {
        expect(update.patch(1)).toEqual({ url: '/users/1', method: 'patch' });
        expect(show.head(1)).toEqual({ url: '/users/1', method: 'head' });
        expect(show.url(1)).toBe('/users/1');
        expect(update.definition).toEqual({ methods: ['put', 'patch'], uri: '/users/{user}', domain: undefined });
    });

    it('keeps the Unicode name of its handler', () => {
        expect(sagÜber()).toEqual({ url: '/gr%C3%BC%C3%9Fe', method: 'get' });
    });

    it('keeps reserved words in the default export', () => {
        expect(users.delete).toBe(deleteMethod);
        expect(users.show).toBe(show);
    });
});

describe('parameters', () => {
    it('are given as a value, in order, or by name', () => {
        expect(show.url('ada')).toBe('/users/ada');
        expect(show.url(['ada'])).toBe('/users/ada');
        expect(show.url({ user: 'ada' })).toBe('/users/ada');
        expect(showMember.url({ team: 'acme', member: 7 })).toBe('//acme.example.com/members/7');
        expect(showMember.url(['acme', 7])).toBe('//acme.example.com/members/7');
    });

    it('are percent-encoded as the framework encodes them', () => {
        expect(show.url('a b/c?d#e')).toBe('/users/a%20b%2Fc%3Fd%23e');
        expect(show.url("it's (fine)!*")).toBe('/users/it%27s%20%28fine%29%21%2A');
        expect(show.url('ünï')).toBe('/users/%C3%BCn%C3%AF');
        expect(show.url('a-b.c_d~e')).toBe('/users/a-b.c_d~e');
    });

    it('cannot leave the route through a dot segment', () => {
        expect(show.url('.')).toBe('/users/%2E');
        expect(show.url('..')).toBe('/users/%2E%2E');
        expect(showFile.url('docs/../secret')).toBe('/files/docs/%2E%2E/secret');
    });

    it('keep the slashes of a wildcard', () => {
        expect(showFile.url('docs/read me.txt')).toBe('/files/docs/read%20me.txt');
    });

    it('cannot leave the host through a wildcard first in the URI', () => {
        const page = action<string, ['get']>({
            handler: 'pages::show',
            methods: ['get'],
            uri: '/{*page}',
            segments: [['', { name: 'page', wildcard: true }]],
        });

        expect(page.url('/evil.example/x')).toBe('/%2Fevil.example/x');
        expect(page.url('//evil.example')).toBe('/%2F/evil.example');
        expect(page.url('docs/intro')).toBe('/docs/intro');
        expect(showFile.url('/evil.example/x')).toBe('/files//evil.example/x');
    });

    it('fill text before a parameter in the same segment', () => {
        expect(showProfile.url(5)).toBe('/user-5');
    });

    it('use the static text of the route already encoded', () => {
        expect(showPost.url('hello')).toBe('/caf%C3%A9/hello');
    });

    it('may leave out trailing optional ones, but not skip one', () => {
        expect(showArchive.url()).toBe('/archive');
        expect(showArchive.url(2026)).toBe('/archive/2026');
        expect(showArchive.url([2026, 12])).toBe('/archive/2026/12');
        expect(showArchive.url({ year: '' })).toBe('/archive');
        expect(() => showArchive.url([undefined, 12] as never)).toThrow('Missing parameter `year`');
        expect(() => showArchive.url({ month: 12 } as never)).toThrow(
            'Missing parameter `year` for `generate::archive::show` (/archive/{year?}/{month?})',
        );
    });

    it('may not outnumber the placeholders, as for the framework', () => {
        expect(() => show.url(['1', '2'] as never)).toThrow(
            'Unused parameter `2` for `generate::users::show` (/users/{user})',
        );
        expect(() => showArchive.url([2026, 12, 31] as never)).toThrow('Unused parameter `31`');
    });

    it('are required, and an empty one counts as missing', () => {
        expect(() => show.url([] as never)).toThrow('Missing parameter `user`');
        expect(() => show.url('')).toThrow('Missing parameter `user`');
    });

    it('fill a domain with single host labels, lowercased', () => {
        expect(showMember.url({ team: 'ACME', member: 1 })).toBe('//acme.example.com/members/1');
        expect(() => showMember.url({ team: 'a.b', member: 1 })).toThrow(
            'Domain parameter `team` must be a single host label',
        );
    });

    it("keep the page's port on a domain", () => {
        vi.stubGlobal('window', { location: new URL('http://acme.localhost:8000/') });

        expect(showMember.url({ team: 'acme', member: 1 })).toBe('//acme.example.com:8000/members/1');
    });

    it('name a reserved word without a label', () => {
        expect(showPackage.url('wayfinder')).toBe('/packages/wayfinder');
    });

    it('by name, that are not in the URI, become the query string', () => {
        expect(show.url({ user: 1, tab: 'posts' } as never)).toBe('/users/1?tab=posts');
    });
});

describe('query strings', () => {
    it('are added with the brackets the framework reads', () => {
        expect(index.url({ query: { page: 2, tags: ['rust', 'php'], filter: { status: 'open' } } })).toBe(
            '/users?page=2&tags%5B%5D=rust&tags%5B%5D=php&filter%5Bstatus%5D=open',
        );
        expect(index.url({ query: { active: true, archived: false, empty: null } })).toBe('/users?active=1&archived=0');
        expect(show(1, { query: { tab: 'posts' } })).toEqual({ url: '/users/1?tab=posts', method: 'get' });
    });

    it("merge into the page's query string, replacing what they name", () => {
        vi.stubGlobal('window', { location: new URL('http://localhost/users?page=3&sort=name&tags[]=a') });

        expect(index.url({ mergeQuery: { page: 4, tags: ['b'] } })).toBe('/users?sort=name&page=4&tags%5B%5D=b');
        expect(index.url({ mergeQuery: { sort: null } })).toBe('/users?page=3&tags%5B%5D=a');
    });

    it('are only added without a page, as when rendering on the server', () => {
        expect(index.url({ mergeQuery: { page: 4 } })).toBe('/users?page=4');
    });
});

describe('forms', () => {
    it('send GET and POST as they are', () => {
        expect(show.form(1)).toEqual({ action: '/users/1', method: 'get' });
    });

    it('spoof other methods with `_method`', () => {
        expect(update.form(1)).toEqual({ action: '/users/1?_method=PUT', method: 'post' });
        expect(update.form.patch(1)).toEqual({ action: '/users/1?_method=PATCH', method: 'post' });
        expect(deleteMethod.form(1, { query: { force: 1 } })).toEqual({
            action: '/users/1?force=1&_method=DELETE',
            method: 'post',
        });
    });

    it('alone say the method, as the framework reads `_method` from the query string too', () => {
        expect(update.form(1, { query: { _method: 'DELETE' } })).toEqual({
            action: '/users/1?_method=PUT',
            method: 'post',
        });
        expect(show.form({ user: 1, _method: 'DELETE' } as never)).toEqual({ action: '/users/1', method: 'get' });
        expect(update(1, { query: { _method: 'DELETE', tab: 'a' } })).toEqual({ url: '/users/1?tab=a', method: 'put' });
    });

    it('are not offered for a route a form cannot send', () => {
        expect('form' in optionsOnly).toBe(false);
        expect(optionsOnly()).toEqual({ url: '/probe', method: 'options' });
    });
});

describe('types', () => {
    it('refuse missing and surplus parameters', () => {
        // @ts-expect-error -- the route needs `user`.
        expect(() => show()).toThrow();
        // @ts-expect-error -- the route takes no parameters, only options.
        expect(index(1)).toEqual({ url: '/users', method: 'get' });
        // @ts-expect-error -- `month` can't be given without `year`.
        expect(() => showArchive({ month: 1 })).toThrow();
        // @ts-expect-error -- a route with only OPTIONS has no form.
        expect(optionsOnly.form).toBeUndefined();
    });
});
