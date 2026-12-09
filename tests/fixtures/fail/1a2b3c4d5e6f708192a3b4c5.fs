FeatureScript 3132;

// The tab a namespaced import resolves to: its file name is the element id, so
// `import(path : "1a2b3c4d5e6f708192a3b4c5", ...)` finds it beside the importing
// file. Not a fixture itself (the harness skips a file named by an element id).

export const plain = 7;

export function addOne(x is number) returns number
{
    return x + 1;
}

export enum ScratchEnum
{
    ALPHA,
    BETA
}

const hidden = 1;
