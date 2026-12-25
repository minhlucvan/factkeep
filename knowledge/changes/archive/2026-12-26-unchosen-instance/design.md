# Design

The new field is `Who.chosen`. It is a plain yes or no, and it is `false` where a stored or sent `Who` does not have it.

The index keeps one list of claims for each agent, sorted by time, and each entry names its instance. So both questions read only the last 24 hours, however many instances there were.

An agent that works in many instances without chosen names shares one depth. An honest one can be stopped by what another one did. A name for the instance, which the client chooses once for each run, ends that.

An agent that holds a task under a chosen name must still name it. Without a chosen name the engine cannot know whether it is the same copy, so it only counts the depth.
