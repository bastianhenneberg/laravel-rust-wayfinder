import { describe, expectTypeOf, it } from 'vitest';

import type {
    PageProps,
    PagePropsByComponent,
    SharedData,
    UsersIndex,
} from '../../../tests/fixtures/generated/wayfinder/pages';

describe('the page props', () => {
    it('are found by the page component', () => {
        expectTypeOf<PageProps<'users/Index'>>().toEqualTypeOf<UsersIndex>();
        expectTypeOf<keyof PagePropsByComponent>().toEqualTypeOf<'Home' | 'super-admin/Theme' | 'users/Index'>();
    });

    it('follow the JSON the handler sends', () => {
        expectTypeOf<UsersIndex['users']['items'][number]>().toHaveProperty('displayName').toEqualTypeOf<string>();
        expectTypeOf<UsersIndex['users']['items'][number]>().toHaveProperty('mail');
        expectTypeOf<UsersIndex['users']['items'][number]>().not.toHaveProperty('password_hash');
        expectTypeOf<UsersIndex['users']['total']>().toEqualTypeOf<number>();
        expectTypeOf<UsersIndex['statuses']>().toEqualTypeOf<Array<'active' | 'on_hold'>>();
    });

    it('leave optional what may not arrive', () => {
        expectTypeOf<UsersIndex['super_admins']>().toEqualTypeOf<{ items: Array<string>; total: number } | undefined>();
        expectTypeOf<UsersIndex['activity']>().toEqualTypeOf<Array<string> | undefined>();
        expectTypeOf<UsersIndex['notice']>().not.toBeUndefined();
        expectTypeOf<SharedData['user']>().toBeNullable();
        expectTypeOf<UsersIndex['users']['items'][number]['deleted_at']>().toEqualTypeOf<string | null>();
    });

    it('refuse a component that has no page', () => {
        // @ts-expect-error `users/Indx` is no page.
        expectTypeOf<PageProps<'users/Indx'>>().toBeNever();
    });
});
