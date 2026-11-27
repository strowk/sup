/*
 * libgit2 "pull" example - shows how to pull remote data into a local branch.
 *
 * Written by the libgit2 contributors
 *
 * To the extent possible under law, the author(s) have dedicated all copyright
 * and related and neighboring rights to this software to the public domain
 * worldwide. This software is distributed without any warranty.
 *
 * You should have received a copy of the CC0 Public Domain Dedication along
 * with this software. If not, see
 * <http://creativecommons.org/publicdomain/zero/1.0/>.
 */

use console::Emoji;
use git2::Repository;
use indicatif::ProgressStyle;
use structopt::StructOpt;
use tracing::{info_span, instrument, Span};
use tracing_indicatif::span_ext::IndicatifSpanExt;

#[derive(StructOpt)]
pub(crate) struct Args {
    pub(crate) arg_remote: Option<String>,
    pub(crate) arg_branch: Option<String>,
}

pub(crate) struct Pulling {}

impl Pulling {
    fn do_fetch<'a>(
        &mut self,
        repo: &'a git2::Repository,
        refs: &[&str],
        remote: &'a mut git2::Remote,
        remote_tracking_ref: &str,
    ) -> Result<git2::AnnotatedCommit<'a>, git2::Error> {
        let mut cb = git2::RemoteCallbacks::new();

        let progress_style = ProgressStyle::with_template(
            "{elapsed:>4.bold.dim} {msg} ({percent}%) {wide_bar:.cyan/blue} {pos:>7}/{len:7}  ",
        )
        .unwrap()
        .progress_chars("=>-");

        let objects_span = info_span!("objects_fetching");
        objects_span.pb_set_style(&progress_style.clone());
        objects_span.pb_set_message("Receiving objects");

        let mut overflow_already_logged = false;

        let mut configured_objects_total = false;

        let mut deltas_span_entered = None;
        let mut objects_span = Some(objects_span.entered());

        cb.transfer_progress(move |stats| {
            if let Some(processing_objects_span) = objects_span.as_mut() {
                if !configured_objects_total {
                    if stats.total_objects() > 0 {
                        processing_objects_span
                            .pb_set_length(stats.total_objects().try_into().unwrap_or(0));
                    }
                    configured_objects_total = true;
                }
                processing_objects_span
                    .pb_set_position(stats.received_objects().try_into().unwrap_or(u64::MAX));

                match stats.received_bytes().try_into() {
                    Ok(received_bytes) => {
                        processing_objects_span.pb_set_message(&format!(
                            "Receiving objects ({})",
                            indicatif::HumanBytes(received_bytes)
                        ));
                    }
                    Err(_) => {
                        if !overflow_already_logged {
                            tracing::warn!("Received objects bytes overflowed");
                            overflow_already_logged = true;
                        }
                    }
                }
                if stats.received_objects() == stats.total_objects() {
                    let bytes: u64 = stats.received_bytes().try_into().unwrap_or(u64::MAX);
                    processing_objects_span.pb_set_style(
                        &ProgressStyle::default_bar()
                            .template(&format!(
                                "{{elapsed:>4.bold.dim}} Received {} objects ({})",
                                stats.received_objects(),
                                indicatif::HumanBytes(bytes)
                            ))
                            .unwrap()
                            .progress_chars("=>-"),
                    );
                    processing_objects_span.pb_tick();
                    processing_objects_span.pb_set_finish_message("");
                    tracing::debug!("Finished receiving objects");
                    if let Some(span) = objects_span.take() {
                        span.exit();
                    }
                }
            }

            if deltas_span_entered.is_none() && stats.total_deltas() > 0 {
                let deltas_span = info_span!("deltas_resolving");
                deltas_span
                        .pb_set_length(stats.total_deltas().try_into().unwrap_or(u64::MAX));
                    deltas_span.pb_set_message("Resolving deltas");
                    deltas_span.pb_set_style(&progress_style);
                deltas_span_entered = Some(deltas_span.entered());
            }

            if let Some(processing_deltas_span) = deltas_span_entered.as_mut() {
                processing_deltas_span
                    .pb_set_position(stats.indexed_deltas().try_into().unwrap_or(u64::MAX));

                if stats.indexed_deltas() == stats.total_deltas() && stats.total_deltas() > 0 {
                    processing_deltas_span.pb_set_style(
                        &ProgressStyle::default_bar()
                            .template(&format!(
                                "{{elapsed:>4.bold.dim}} Resolved {} deltas",
                                stats.indexed_deltas()
                            ))
                            .unwrap(),
                    );
                    processing_deltas_span.pb_tick();
                    processing_deltas_span.pb_set_finish_message("");
                    tracing::debug!("Finished resolving deltas");
                    if let Some(span) = deltas_span_entered.take() {
                        span.exit();
                    }
                }
            }
            true
        });

        cb.credentials(|url, username_from_url, allowed_types| {
            crate::credentials::callback(url, username_from_url, &allowed_types, repo)
        });

        let mut fo = git2::FetchOptions::new();
        fo.remote_callbacks(cb);
        // Always fetch all tags.
        // Perform a download and also update tips
        fo.download_tags(git2::AutotagOption::All);
        tracing::debug!("Fetching {} for repo", remote.name().unwrap());
        remote.fetch(refs, Some(&mut fo), None)?;

        // If there are local objects (we got a thin pack), then tell the user
        // how many objects we saved from having to cross the network.
        let stats = remote.stats();
        if stats.local_objects() > 0 {
            tracing::debug!(
                "Received {}/{} objects in {} bytes (used {} local objects)",
                stats.indexed_objects(),
                stats.total_objects(),
                stats.received_bytes(),
                stats.local_objects()
            );
        } else {
            tracing::debug!(
                "Received {}/{} objects in {} bytes",
                stats.indexed_objects(),
                stats.total_objects(),
                stats.received_bytes()
            );
        }

        // After fetch, return the AnnotatedCommit for the remote-tracking branch
        let fetch_ref = repo.find_reference(remote_tracking_ref)?;
        repo.reference_to_annotated_commit(&fetch_ref)
    }

    fn fast_forward(
        &mut self,
        repo: &Repository,
        lb: &mut git2::Reference,
        rc: &git2::AnnotatedCommit,
    ) -> Result<(), git2::Error> {
        let name = match lb.name() {
            Some(s) => s.to_string(),
            None => String::from_utf8_lossy(lb.name_bytes()).to_string(),
        };
        let msg = format!("Fast-Forward: Setting {} to id: {}", name, rc.id());
        tracing::debug!("{}", msg);
        lb.set_target(rc.id(), &msg)?;
        repo.set_head(&name)?;
        repo.checkout_head(Some(
            git2::build::CheckoutBuilder::default()
                // For some reason the force is required to make the working directory actually get updated
                // I suspect we should be adding some logic to handle dirty working directory states
                // but this is just an example so maybe not.
                .force(),
        ))?;
        Ok(())
    }

    fn normal_merge(
        &mut self,
        repo: &Repository,
        local: &git2::AnnotatedCommit,
        remote: &git2::AnnotatedCommit,
    ) -> Result<(), git2::Error> {
        let local_tree = repo.find_commit(local.id())?.tree()?;
        let remote_tree = repo.find_commit(remote.id())?.tree()?;
        let ancestor = repo
            .find_commit(repo.merge_base(local.id(), remote.id())?)?
            .tree()?;
        let mut idx = repo.merge_trees(&ancestor, &local_tree, &remote_tree, None)?;

        if idx.has_conflicts() {
            tracing::debug!("Merge conflicts detected...");
            repo.checkout_index(Some(&mut idx), None)?;
            // Set up merge state files so that the next git commit will be a merge commit
            use std::fs::File;
            use std::io::Write;
            // .git/MERGE_HEAD: remote commit id
            let git_dir = repo.path();
            let merge_head_path = git_dir.join("MERGE_HEAD");
            let mut merge_head = File::create(&merge_head_path)
                .map_err(|e| git2::Error::from_str(&format!("Failed to create MERGE_HEAD: {e}")))?;
            writeln!(merge_head, "{}", remote.id())
                .map_err(|e| git2::Error::from_str(&format!("Failed to write MERGE_HEAD: {e}")))?;
            // .git/MERGE_MSG: default merge message
            let merge_msg_path = git_dir.join("MERGE_MSG");
            let mut merge_msg = File::create(&merge_msg_path)
                .map_err(|e| git2::Error::from_str(&format!("Failed to create MERGE_MSG: {e}")))?;
            writeln!(merge_msg, "Merge: {} into {}", remote.id(), local.id())
                .map_err(|e| git2::Error::from_str(&format!("Failed to write MERGE_MSG: {e}")))?;
            // .git/MERGE_MODE: empty file (default)
            let merge_mode_path = git_dir.join("MERGE_MODE");
            File::create(&merge_mode_path)
                .map_err(|e| git2::Error::from_str(&format!("Failed to create MERGE_MODE: {e}")))?;
            return Err(git2::Error::from_str(
                "Merge conflicts detected, please resolve them manually.",
            ));
        }
        let result_tree = repo.find_tree(idx.write_tree_to(repo)?)?;
        // now create the merge commit
        let msg = format!("Merge: {} into {}", remote.id(), local.id());
        let sig = repo.signature()?;
        let local_commit = repo.find_commit(local.id())?;
        let remote_commit = repo.find_commit(remote.id())?;
        // Do our merge commit and set current branch head to that commit.
        let _merge_commit = repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            &msg,
            &result_tree,
            &[&local_commit, &remote_commit],
        )?;
        // Set working tree to match head.
        repo.checkout_head(None)?;
        Ok(())
    }

    fn do_rebase<'a>(
        &mut self,
        repo: &'a Repository,
        fetch_commit: &git2::AnnotatedCommit<'a>,
    ) -> Result<(), git2::Error> {
        // Rebase the current branch (HEAD) onto the fetched remote commit, the
        // same shape as `git rebase <upstream>`.
        let head_commit = repo.reference_to_annotated_commit(&repo.head()?)?;
        let mut rebase = repo.rebase(Some(&head_commit), Some(fetch_commit), None, None)?;
        step_rebase(repo, &mut rebase)
    }

    #[instrument(skip_all)]
    fn do_merge<'a>(
        &mut self,
        repo: &'a Repository,
        remote_branch: &str,
        fetch_commit: git2::AnnotatedCommit<'a>,
    ) -> Result<(), git2::Error> {
        let span = Span::current();
        span.pb_set_message("Merging changes");

        // 1. do a merge analysis
        let analysis = repo.merge_analysis(&[&fetch_commit])?;

        tracing::debug!("Merge analysis: {:?}", analysis.0);
        // 2. Do the appopriate merge
        if analysis.0.is_fast_forward() {
            tracing::debug!("Doing a fast forward");
            // do a fast forward
            let refname = format!("refs/heads/{remote_branch}");
            match repo.find_reference(&refname) {
                Ok(mut r) => {
                    self.fast_forward(repo, &mut r, &fetch_commit)?;
                }
                Err(_) => {
                    // The branch doesn't exist so just set the reference to the
                    // commit directly. Usually this is because you are pulling
                    // into an empty repository.
                    repo.reference(
                        &refname,
                        fetch_commit.id(),
                        true,
                        &format!("Setting {} to {}", remote_branch, fetch_commit.id()),
                    )?;
                    repo.set_head(&refname)?;
                    repo.checkout_head(Some(
                        git2::build::CheckoutBuilder::default()
                            .allow_conflicts(true)
                            .conflict_style_merge(true)
                            .force(),
                    ))?;
                }
            };
            set_merge_finish_message(&span, remote_branch);
        } else if analysis.0.is_normal() {
            // The branches have diverged. Respect the user's pull configuration:
            // rebase our local commits onto the remote when configured, otherwise
            // create a merge commit (the historical default).
            let local_branch = repo
                .head()
                .ok()
                .and_then(|h| h.shorthand().map(|s| s.to_string()));
            if should_rebase(repo, local_branch.as_deref()) {
                tracing::debug!("Doing a rebase");
                self.do_rebase(repo, &fetch_commit)?;
                set_rebase_finish_message(&span, remote_branch);
            } else {
                tracing::debug!("Doing a normal merge");
                // do a normal merge
                let head_commit = repo.reference_to_annotated_commit(&repo.head()?)?;
                self.normal_merge(repo, &head_commit, &fetch_commit)?;
                set_merge_finish_message(&span, remote_branch);
            }
        } else {
            tracing::debug!("Nothing to merge, continue");
        }
        Ok(())
    }

    pub(crate) fn pull_run(&mut self, args: &Args) -> Result<(), git2::Error> {
        let remote_name = args.arg_remote.as_ref().map(|s| &s[..]).unwrap_or("origin");
        let remote_branch = args.arg_branch.as_ref().map(|s| &s[..]).unwrap_or("master");
        tracing::debug!("Pulling from remote: {}/{}", remote_name, remote_branch);
        let repo = Repository::open(".")?;
        let mut remote = repo.find_remote(remote_name)?;

        // Build refspec: refs/heads/main:refs/remotes/origin/main
        let refspec =
            format!("refs/heads/{remote_branch}:refs/remotes/{remote_name}/{remote_branch}",);
        let remote_refname = format!("refs/remotes/{remote_name}/{remote_branch}");
        let fetch_commit = self.do_fetch(&repo, &[&refspec], &mut remote, &remote_refname)?;
        self.do_merge(&repo, remote_branch, fetch_commit)
    }
}

static MERGE: Emoji<'_, '_> = Emoji("🔀  ", "");
static REBASE: Emoji<'_, '_> = Emoji("🔃  ", "");

fn set_merge_finish_message(span: &Span, remote_branch: &str) {
    span.pb_set_finish_message(&format!("{MERGE}Merged branch {remote_branch}"));
}

fn set_rebase_finish_message(span: &Span, remote_branch: &str) {
    span.pb_set_finish_message(&format!("{REBASE}Rebased onto {remote_branch}"));
}

/// Decide whether a diverged pull should rebase instead of merge, following
/// git's own precedence: a `branch.<name>.rebase` setting overrides the global
/// `pull.rebase`. Anything unset means merge (git's default).
fn should_rebase(repo: &Repository, branch: Option<&str>) -> bool {
    let config = match repo.config() {
        Ok(config) => config,
        Err(_) => return false,
    };
    if let Some(branch) = branch {
        if let Ok(value) = config.get_string(&format!("branch.{branch}.rebase")) {
            return parse_rebase_config(&value);
        }
    }
    match config.get_string("pull.rebase") {
        Ok(value) => parse_rebase_config(&value),
        Err(_) => false,
    }
}

/// Interpret a `pull.rebase` / `branch.<name>.rebase` value. Besides the boolean
/// forms, git accepts the strategies `merges`, `interactive`, and `preserve`;
/// all of them still mean "rebase" as far as merge-vs-rebase is concerned.
fn parse_rebase_config(value: &str) -> bool {
    match value.trim().to_ascii_lowercase().as_str() {
        "false" | "no" | "off" | "0" => false,
        // A valueless `[pull] rebase` reads back as an empty string, which git
        // treats as boolean true.
        "" | "true" | "yes" | "on" | "1" | "interactive" | "i" | "merges" | "m" | "preserve"
        | "p" => true,
        _ => false,
    }
}

/// Advance an in-progress rebase, committing each applied patch. Returns `Ok(())`
/// once the rebase finishes cleanly. If a patch produces conflicts, the rebase is
/// left in progress and an error is returned so the caller can prompt the user to
/// resolve them and run `sup --continue`.
fn step_rebase(repo: &Repository, rebase: &mut git2::Rebase) -> Result<(), git2::Error> {
    let sig = repo.signature()?;
    while let Some(operation) = rebase.next() {
        operation?;
        if repo.index()?.has_conflicts() {
            tracing::debug!("Rebase conflicts detected...");
            return Err(git2::Error::from_str(
                "Rebase conflicts detected, please resolve them manually.",
            ));
        }
        match rebase.commit(None, &sig, None) {
            Ok(_) => {}
            // The patch is already contained in the upstream; git skips such
            // commits during a rebase, so do the same.
            Err(e) if e.code() == git2::ErrorCode::Applied => {}
            Err(e) => return Err(e),
        }
    }
    rebase.finish(Some(&sig))?;
    Ok(())
}

/// Resume a rebase that was interrupted by conflicts. The caller must have staged
/// the resolved files. Commits the operation whose conflicts were just resolved,
/// then plays out the remaining operations.
pub(crate) fn continue_rebase(repo: &Repository) -> Result<(), git2::Error> {
    let sig = repo.signature()?;
    let mut rebase = repo.open_rebase(None)?;
    if repo.index()?.has_conflicts() {
        return Err(git2::Error::from_str(
            "Cannot continue: rebase conflicts still present. Please resolve and stage all files.",
        ));
    }
    match rebase.commit(None, &sig, None) {
        Ok(_) => {}
        Err(e) if e.code() == git2::ErrorCode::Applied => {}
        Err(e) => return Err(e),
    }
    step_rebase(repo, &mut rebase)
}

/// Abort an in-progress rebase, resetting the branch back to where the rebase
/// started and cleaning up its on-disk state.
pub(crate) fn abort_rebase(repo: &Repository) -> Result<(), git2::Error> {
    repo.open_rebase(None)?.abort()
}
