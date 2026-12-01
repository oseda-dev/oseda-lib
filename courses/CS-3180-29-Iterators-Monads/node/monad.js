// a formal monad only needs a function for this
const boxing_fn = x => [x];
const unboxing_fn = x => x[0];

const data = 2;

// using an array as a wrapper monad
let monad = boxing_fn(data) // into array
    .map(x => x + 1) // returns arr
    .map(x => x * 3) // returns arr
    .map(x => x / 2) // returns arr

const result = unboxing_fn(monad); // returns value
console.log(result);
