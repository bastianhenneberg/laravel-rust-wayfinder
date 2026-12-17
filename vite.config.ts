import { defineConfig } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: [
            'target/**',
            // The framework's skills, copied as they come: the script that finds its docs prints the path.
            '.agents/skills/**',
            '.claude/skills/**',
        ],
        // No leftovers: debug output, TODO notes and silenced checks without a reason.
        rules: {
            'no-console': 'error',
            'no-warning-comments': 'error',
            'typescript/ban-ts-comment': 'error',
            'unicorn/no-abusive-eslint-disable': 'error',
        },
        options: { denyWarnings: true, typeAware: true, typeCheck: true },
    },
    fmt: {
        printWidth: 120,
        tabWidth: 4,
        singleQuote: true,
        // The fixtures are compared byte for byte with what `wayfinder:generate` and the Rust tests write; the
        // skills CLI writes the rest.
        ignorePatterns: [
            '**/*.md',
            'tests/fixtures/generated/actions/**',
            // ts-rs writes the types the props use on one line each, and applications leave the file unformatted too.
            'tests/fixtures/generated/wayfinder/pages.ts',
            'tests/fixtures/route-urls.json',
            '.agents/skills/**',
            '.claude/skills/**',
            'skills-lock.json',
        ],
    },
    test: {
        include: ['resources/js/tests/**/*.test.ts'],
    },
});
