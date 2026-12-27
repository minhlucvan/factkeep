# Spec Delta

## ADDED Requirements

### Requirement: A task names what it must give
Whoever asks for a task SHALL be able to name the results that it must give, and for each the form in words. `TASK.md` SHALL show each name as the path below `outputs/`, with its form beside it. A name that the task may not write MUST be refused when the task is asked for.

#### Scenario: An agent reads what it must give
- **GIVEN** a task that must give `results/east` in the form "one line, `ANSWER: ` and then the number"
- **WHEN** it is pulled
- **THEN** `TASK.md` names `outputs/results/east.md` and this form in the same place

#### Scenario: A result outside of the scope
- **WHEN** someone asks for a task with the scope `prices` that must give `reports/may`
- **THEN** it is refused, and the error names both

#### Scenario: A task names no result
- **WHEN** a task that names none is pulled and finished
- **THEN** everything goes on as before

### Requirement: A named result is not forgotten
A push that ends a task MUST be refused while a result that the task names was not written under this claim. The error SHALL name each missing one with its path, and an output of this push whose name ends in the same part. A note that says why SHALL let the task end all the same, and whoever asked SHALL see that the result is missing.

#### Scenario: A result has the wrong name
- **GIVEN** a task that must give `results/east`
- **WHEN** its agent writes `outputs/east.md` and runs `push --done`
- **THEN** nothing is written, and the error names `outputs/results/east.md` and the file `outputs/east.md`

#### Scenario: A result cannot be given
- **WHEN** the agent ends the task with a note that says why there is no result
- **THEN** the task ends, and the outbox shows the note and the missing result

#### Scenario: A result came with an earlier push
- **GIVEN** a push without `--done` that wrote `results/east` under this claim
- **WHEN** the agent runs `push --done`
- **THEN** the task ends

### Requirement: The time of a claim can be corrected
Pulling a task that the same instance holds, with `--minutes`, SHALL set the claim to end that many minutes from now, also earlier than before. It MUST NOT count as another claim, and the answer SHALL say when the claim ends.

#### Scenario: An agent forgot the minutes
- **GIVEN** an instance that pulled a task without `--minutes`
- **WHEN** it pulls the same task with `--minutes 5`
- **THEN** the claim ends five minutes from now, and the task still counts one try

#### Scenario: Someone else holds it
- **WHEN** another instance pulls that task with `--minutes 5`
- **THEN** it is refused, and the claim stays as it was
