import { defineConfig } from 'vite-plus';

export default defineConfig({
    lint: {
        ignorePatterns: ['target/**'],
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
        // The fixtures are compared byte for byte with what `wayfinder:generate` writes; the skills CLI writes
        // the rest.
        ignorePatterns: ['**/*.md', 'tests/fixtures/generated/actions/**', '.agents/**', 'skills-lock.json'],
    },
    test: {
        include: ['resources/js/tests/**/*.test.ts'],
    },
});
