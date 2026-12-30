import type { ChangedTask, ChangeTask, MovedTask, MoveTask, OpenedTask, TakeForDay, TaskIs, TaskLine } from "../../client/shapes.ts";
import { pageAddress } from "../journal/index.tsx";
import { actOn } from "../page/index.tsx";
import { myTasks, taskOf, TODAY } from "../questions.ts";
import { useGoing, useSpace, useTelling } from "../using.tsx";
import { dayId, plainTitle, whyOf } from "../words.ts";
import { STANDS, whereIs, type Standing } from "./people.ts";

export type TaskChange = Omit<ChangeTask, "task" | "saw">;

/** Moves and changes tasks by hand. Each says what it did, with the way back that the server gave. `lists` are the
 * questions whose answers are old then, and `page` is the page of the work, if that can be new. */
export function useTaskActs(lists: readonly string[] = [], page = "") {
  const space = useSpace();
  const { say, tell } = useTelling();
  const { go } = useGoing();
  const touched = (task: string) => [TODAY, myTasks(dayId(new Date())), taskOf(task), ...lists];
  const sendMove = (ask: MoveTask) => actOn<MovedTask>(space, page, "/v1/do/task.move", ask, touched(ask.task));
  const sendChange = (ask: ChangeTask) => actOn<ChangedTask>(space, page, "/v1/do/task.change", ask, touched(ask.task));
  const sendTake = (ask: TakeForDay) => space.act<{ undo: TakeForDay }>("/v1/do/today.take", ask, touched(ask.task));
  const failed = (error: unknown) => tell(whyOf(error));
  return {
    move: async (line: TaskLine, to: Standing) => {
      try {
        const { undo } = await sendMove({ task: line.key, saw: line.version, ...(to === "writing" ? { to: "to_do", writing: true } : { to }) });
        say({ says: `${plainTitle(line.title)}: ${STANDS[to].words}.`, ...(undo && { undo: () => void sendMove(undo).catch(failed) }) });
      } catch (error) {
        failed(error);
      }
    },
    change: async (line: TaskLine, what: TaskChange, says: string) => {
      try {
        const { undo, works_by_older } = await sendChange({ task: line.key, saw: line.version, ...what });
        say({ says: works_by_older ? `${says} The agent that works on it hears of it with its next request.` : says, undo: () => void sendChange(undo).catch(failed) });
        return true;
      } catch (error) {
        failed(error);
        return false;
      }
    },
    /** Takes it for a day of this person, or for none. Nobody else learns of it, and the task stays as it is. */
    take: async (line: TaskLine, day: string | undefined, says: string) => {
      try {
        const { undo } = await sendTake({ task: line.key, ...(day !== undefined && { day }) });
        say({ says, undo: () => void sendTake(undo).catch(failed) });
      } catch (error) {
        failed(error);
      }
    },
    /** Its own page, which is made the first time. */
    open: async (line: TaskLine) => {
      try {
        const { page } = await space.act<OpenedTask>("/v1/do/task.open_page", { task: line.key, saw: line.version }, touched(line.key));
        go(pageAddress(page.key));
      } catch (error) {
        failed(error);
      }
    },
  };
}
export type TaskActs = ReturnType<typeof useTaskActs>;

/** What a press on the box before a task does: it is done, or it is open again. */
export const ticked = (line: TaskLine): TaskIs => (whereIs(line) === "done" ? "to_do" : "done");
