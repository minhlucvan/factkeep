import type { Policy, Trust } from "../../client/shapes.ts";
import { folderAddress, TRUST } from "../questions.ts";
import { useAnswer } from "../using.tsx";
import { longDay, nameOf } from "../words.ts";
import { To } from "./parts.tsx";

/** Whether an approved version of this page would be a policy. */
export const isPolicy = (key: string): boolean => key.startsWith("policies/");

/** The approved version, if this page is a policy. The page itself does not know it in the trash or in an old version. */
export function usePolicy(key: string): Policy | undefined {
  const { value } = useAnswer<Trust>(isPolicy(key) ? TRUST : null);
  return value?.policies.find((one) => one.key === key);
}

/** Since when it holds, or nothing if it does not any more. */
const holds = ({ stands, from: first }: Policy): string | undefined => (stands === "ended" ? undefined : stands === "later" && first ? `holds from ${longDay(first)}` : "holds");

/** That the approved version counts as long as nobody says yes to the newer one that stands here. */
export function StillHolds({ policy, me, after }: { policy: Policy; me: string; after: "no" | "nothing" }) {
  const says = holds(policy);
  if (!says) return null;
  const { key, version, approved_by: by } = policy;
  const it = (
    <To to={folderAddress(key, [["v", String(version)]])}>
      {after === "no" ? "The" : "the"} version that {by === undefined ? "a person" : by === me ? "you" : <bdi>{nameOf(by)}</bdi>} approved
    </To>
  );
  if (after === "nothing") return <>Until a person says yes, {it} {says}.</>;
  return <>{it} {says === "holds" ? "still holds" : says}.</>;
}

/** Whoever puts a policy into the trash only suggests that. */
export function InTheTrash({ policy }: { policy: Policy | undefined }) {
  const says = policy && holds(policy);
  return says ? <>This policy is in the trash, but it {says} until a person says yes to that.</> : <>This page is in the trash.</>;
}

/** Where it is found from the trash. A policy that holds is still in the list of policies. */
export const AllHere = ({ policy }: { policy: Policy | undefined }) => (policy && holds(policy) ? <>Its versions are all here.</> : <>It is in no list, and its versions are all here.</>);

/** What an older version is: the one that holds, or one of the past. */
export function WasThen({ policy, version }: { policy: Policy | undefined; version: number }) {
  const says = policy?.version === version ? holds(policy) : undefined;
  if (!says) return <>This is how the page was then.</>;
  return <>This is the version that {says}. {policy?.newer_waits ? "A newer one waits for a yes." : "A person said no to a newer one."}</>;
}
