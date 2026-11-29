import { greet } from "./index";
import { add } from "./utils";

export function run(): string {
  return `${greet("CodeAtlas")} ${add(1, 2)}`;
}
