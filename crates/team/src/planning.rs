//! Plans: an agent writes one as a page under its task, and the yes of a person makes the tasks from it.
//!
//! Nothing here works yet. Each function refuses, so that the tests of the scenarios are red.

use factkeep_contract::Store;

use crate::Error;
use crate::shapes::{
    AnswerPlan, Around, BeginJob, ChangePlan, GivePlan, HandOver, JobAsk, JobShown, Line, StartPlan, Who,
};
use crate::team::Team;

fn not_yet<T>() -> Result<T, Error> {
    Err(Error::Invalid("plans are not built yet".into()))
}

#[expect(clippy::unused_async, reason = "it asks the store once it is built")]
impl<S: Store> Team<S> {
    /// Makes a task and its page out of what a person said. Needs `work`, and a person.
    pub async fn begin_job(&self, _who: &Who, _ask: &BeginJob) -> Result<JobShown, Error> {
        not_yet()
    }

    /// A job as a whole, by any of its tasks. Needs `read`.
    pub async fn job(&self, _who: &Who, _ask: &JobAsk, _around: &Around) -> Result<JobShown, Error> {
        not_yet()
    }

    /// Hands in the plan of a job, and ends the claim. Needs `work`, and the claim.
    pub async fn give_plan(&self, _who: &Who, _ask: &GivePlan, _around: &Around) -> Result<JobShown, Error> {
        not_yet()
    }

    /// Says what should be different, and gives the job back to its agent. Needs `work`, and a person.
    pub async fn change_plan(
        &self,
        _who: &Who,
        _ask: &ChangePlan,
        _around: &Around,
    ) -> Result<JobShown, Error> {
        not_yet()
    }

    /// Answers a question of a plan, and lets go on what waited only for that. Needs `approve`, and a person.
    pub async fn answer_plan(
        &self,
        _who: &Who,
        _ask: &AnswerPlan,
        _around: &Around,
    ) -> Result<JobShown, Error> {
        not_yet()
    }

    /// The yes to exactly the plan that was shown. Needs `approve`, and a person.
    pub async fn start_plan(
        &self,
        _who: &Who,
        _ask: &StartPlan,
        _around: &Around,
    ) -> Result<JobShown, Error> {
        not_yet()
    }

    /// Gives a task to another agent, with what was done so far. Needs `work`, and the claim.
    pub async fn hand_over(&self, _who: &Who, _ask: &HandOver) -> Result<Line, Error> {
        not_yet()
    }
}
