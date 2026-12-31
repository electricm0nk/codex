import { catalogOnce } from './catalogOnce';
import { assertEqual } from '../testSupport/asserts';

async function testSameArgumentsLoadOnce() {
  let calls = 0;
  const load = catalogOnce(async (name: string) => {
    calls += 1;
    return `${name}:${calls}`;
  });
  const [a, b] = [await load('x'), await load('x')];
  assertEqual(calls, 1, 'one loader call for two calls with the same arguments');
  assertEqual(a, b, 'both calls resolve to the same value');
}

async function testRejectedLoadIsTriedAgain() {
  let calls = 0;
  const load = catalogOnce(async () => {
    calls += 1;
    if (calls === 1) throw new Error('first load fails');
    return 'ok';
  });
  let failed = false;
  try {
    await load();
  } catch {
    failed = true;
  }
  assertEqual(failed, true, 'the first call rejects');
  assertEqual(await load(), 'ok', 'the next call tries again');
  assertEqual(calls, 2, 'a rejected load is not kept');
}

async function testDifferentArgumentsAreSeparateEntries() {
  let calls = 0;
  const load = catalogOnce(async (filter: { school: string | null }) => {
    calls += 1;
    return filter.school;
  });
  await load({ school: 'Evocation' });
  await load({ school: null });
  await load({ school: 'Evocation' });
  assertEqual(calls, 2, 'two argument sets are two entries');
}

async function main() {
  await testSameArgumentsLoadOnce();
  await testRejectedLoadIsTriedAgain();
  await testDifferentArgumentsAreSeparateEntries();
}

main().catch((error: unknown) => {
  console.error(error);
  process.exit(1);
});
