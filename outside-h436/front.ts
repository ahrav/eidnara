// Seat h436: `eval:compare` up to the first call of the model, with the arguments as given. The model's place holds a
// function that ends the command there, so a state that the command's own checks let through starts no arm, and no
// call leaves this process. For the refusals of the arguments and of the files that the command opens itself.
//   cd packages/e2e-tests && bun ../../outside-h436/front.ts <arguments of eval:compare>
import { main } from "../packages/e2e-tests/scripts/eval-compare";

const status = await main(process.argv.slice(2), {
    upstream: () => {
        throw new Error("h436 front: every check ahead of the arms passed; the model would be asked now");
    },
    start: () => 0,
});
process.exit(status);
