import { createReadStream } from "node:fs";
import { createInterface } from "node:readline";

const stream = createReadStream("input.txt", { encoding: "utf-8" });
const lines = createInterface({
  input: stream,
  crlfDelay: Infinity,
});
const map = new Map<number, number>();

for await (const line of lines) {
  const id = parseInt(line);
  map.set(id, (map.get(id) ?? 0) + 1);
}

const sorted = map
  .entries()
  .toArray()
  .toSorted((a, b) => a[1] - b[1]);

const part1Output = sorted
  .slice(-3)
  .map((entry) => entry[0])
  .reduce((previous, current) => previous * current, 1);
const part2Output = sorted
  .slice(0, 3)
  .map((entry) => entry[0])
  .reduce((previous, current) => previous * current, 1);

console.log(part1Output);
console.log(part2Output);
