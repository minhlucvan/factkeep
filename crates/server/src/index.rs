//! What follows from the pages of a workspace, to find it faster than by reading them. The store stays the truth.

#[cfg_attr(not(test), expect(dead_code, reason = "the lists read it in 2.3 of save-the-index"))]
mod derive;
#[cfg_attr(not(test), expect(dead_code, reason = "the lists read it in 2.3 of save-the-index"))]
mod file;
#[cfg_attr(not(test), expect(dead_code, reason = "the lists read it in 2.3 of save-the-index"))]
mod follow;
#[cfg(test)]
mod same;
#[cfg_attr(not(test), expect(dead_code, reason = "the lists read it in 2.3 of save-the-index"))]
mod search;
#[cfg_attr(not(test), expect(dead_code, reason = "the lists read it in 2.3 of save-the-index"))]
mod take;
#[cfg_attr(not(test), expect(dead_code, reason = "the lists read it in 2.3 of save-the-index"))]
mod words;
