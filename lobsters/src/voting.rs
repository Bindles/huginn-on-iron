//! Voting, recounting and karma updates.
//!
//! A vote row is the source of truth. Counters and hotness are recomputed
//! from the rows after each change so they cannot drift from the unique rows.

use iron::prelude::*;

use crate::models::{hotness_for, Comment, Story, User, Vote};

async fn apply_karma(db: &Database, user_id: i64, delta: i64) -> Result<()> {
    if delta == 0 {
        return Ok(());
    }
    match User::find(db, user_id).await {
        Ok(mut user) => {
            user.karma += delta;
            user.updated_at = iron::time::now_rfc3339();
            user.save(db).await?;
            Ok(())
        }
        Err(error) if error.kind() == "not_found" => Ok(()),
        Err(error) => Err(error),
    }
}

/// Recount a story's votes and comments, then recompute hotness.
pub async fn recount_story(db: &Database, story_id: i64) -> Result<Story> {
    let mut story = Story::find(db, story_id).await?;
    let votes: Vec<Vote> = Vote::query(db).where_eq("story_id", story_id).all().await?;
    let upvotes = votes.iter().filter(|vote| vote.vote > 0).count() as i64;
    let downvotes = votes.iter().filter(|vote| vote.vote < 0).count() as i64;
    let comments_count = Comment::query(db)
        .where_eq("story_id", story_id)
        .count()
        .await? as i64;
    story.upvotes = upvotes;
    story.downvotes = downvotes;
    story.score = upvotes - downvotes;
    story.comments_count = comments_count;
    story.hotness = hotness_for(story.score, &story.created_at);
    story.updated_at = iron::time::now_rfc3339();
    story.save(db).await?;
    Ok(story)
}

pub async fn cast_story_vote(
    db: &Database,
    voter: &User,
    story_id: i64,
    value: i64,
) -> Result<String> {
    let story = Story::find(db, story_id).await?;
    if story.is_moderated {
        return Err(Error::not_found("Story not found."));
    }
    let voter_id = voter.id.unwrap_or_default();
    let existing = Vote::query(db)
        .where_eq("user_id", voter_id)
        .where_eq("story_id", story_id)
        .first()
        .await?;
    let old = existing.as_ref().map(|vote| vote.vote).unwrap_or(0);
    if old == value {
        return Ok("You already voted on this story.".into());
    }
    match existing {
        Some(mut vote) => {
            vote.vote = value;
            vote.created_at = iron::time::now_rfc3339();
            vote.save(db).await?;
        }
        None => {
            Vote {
                user_id: voter_id,
                story_id: Some(story_id),
                comment_id: None,
                vote: value,
                reason: None,
                created_at: iron::time::now_rfc3339(),
                ..Vote::default()
            }
            .save(db)
            .await?;
        }
    }
    recount_story(db, story_id).await?;
    apply_karma(db, story.user_id, value - old).await?;
    Ok(if value > 0 {
        "Upvoted the story.".into()
    } else {
        "Downvoted the story.".into()
    })
}

pub async fn remove_story_vote(db: &Database, voter: &User, story_id: i64) -> Result<String> {
    let story = Story::find(db, story_id).await?;
    let voter_id = voter.id.unwrap_or_default();
    let existing = Vote::query(db)
        .where_eq("user_id", voter_id)
        .where_eq("story_id", story_id)
        .first()
        .await?;
    let Some(mut existing) = existing else {
        return Ok("You had not voted on this story.".into());
    };
    let old = existing.vote;
    existing.destroy(db).await?;
    recount_story(db, story_id).await?;
    apply_karma(db, story.user_id, -old).await?;
    Ok("Vote removed.".into())
}

async fn recount_comment(db: &Database, comment_id: i64) -> Result<Comment> {
    let mut comment = Comment::find(db, comment_id).await?;
    let votes: Vec<Vote> = Vote::query(db)
        .where_eq("comment_id", comment_id)
        .all()
        .await?;
    let upvotes = votes.iter().filter(|vote| vote.vote > 0).count() as i64;
    let downvotes = votes.iter().filter(|vote| vote.vote < 0).count() as i64;
    comment.upvotes = upvotes;
    comment.downvotes = downvotes;
    comment.score = upvotes - downvotes;
    comment.updated_at = iron::time::now_rfc3339();
    comment.save(db).await?;
    Ok(comment)
}

pub async fn cast_comment_vote(
    db: &Database,
    voter: &User,
    comment_id: i64,
    value: i64,
) -> Result<String> {
    let comment = Comment::find(db, comment_id).await?;
    if !comment.is_visible() {
        return Err(Error::not_found("Comment not found."));
    }
    let voter_id = voter.id.unwrap_or_default();
    let existing = Vote::query(db)
        .where_eq("user_id", voter_id)
        .where_eq("comment_id", comment_id)
        .first()
        .await?;
    let old = existing.as_ref().map(|vote| vote.vote).unwrap_or(0);
    if old == value {
        return Ok("You already voted on this comment.".into());
    }
    match existing {
        Some(mut vote) => {
            vote.vote = value;
            vote.created_at = iron::time::now_rfc3339();
            vote.save(db).await?;
        }
        None => {
            Vote {
                user_id: voter_id,
                story_id: None,
                comment_id: Some(comment_id),
                vote: value,
                reason: None,
                created_at: iron::time::now_rfc3339(),
                ..Vote::default()
            }
            .save(db)
            .await?;
        }
    }
    recount_comment(db, comment_id).await?;
    apply_karma(db, comment.user_id, value - old).await?;
    Ok("Upvoted the comment.".into())
}

pub async fn remove_comment_vote(db: &Database, voter: &User, comment_id: i64) -> Result<String> {
    let comment = Comment::find(db, comment_id).await?;
    let voter_id = voter.id.unwrap_or_default();
    let existing = Vote::query(db)
        .where_eq("user_id", voter_id)
        .where_eq("comment_id", comment_id)
        .first()
        .await?;
    let Some(mut existing) = existing else {
        return Ok("You had not voted on this comment.".into());
    };
    let old = existing.vote;
    existing.destroy(db).await?;
    recount_comment(db, comment_id).await?;
    apply_karma(db, comment.user_id, -old).await?;
    Ok("Vote removed.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn vote_recounts_and_karma_follow_the_vote_rows() {
        let db = Database::memory();
        db.migrate(&crate::migrations::all()).await.unwrap();
        let mut author = User {
            username: "author".into(),
            email: "author@example.com".into(),
            password_digest: "x".into(),
            ..User::default()
        };
        author.save(&db).await.unwrap();
        let mut voter = User {
            username: "voter".into(),
            email: "voter@example.com".into(),
            password_digest: "x".into(),
            ..User::default()
        };
        voter.save(&db).await.unwrap();
        let mut story = Story {
            user_id: author.id.unwrap(),
            title: "A story".into(),
            short_id: "abc1234".into(),
            created_at: iron::time::now_rfc3339(),
            ..Story::default()
        };
        story.save(&db).await.unwrap();
        let story_id = story.id.unwrap();

        cast_story_vote(&db, &voter, story_id, 1).await.unwrap();
        let after = Story::find(&db, story_id).await.unwrap();
        assert_eq!((after.score, after.upvotes, after.downvotes), (1, 1, 0));
        assert!(after.hotness > 0.0);
        assert_eq!(User::find(&db, author.id.unwrap()).await.unwrap().karma, 1);

        // A second vote from the same user updates rather than failing.
        cast_story_vote(&db, &voter, story_id, -1).await.unwrap();
        let after = Story::find(&db, story_id).await.unwrap();
        assert_eq!((after.score, after.upvotes, after.downvotes), (-1, 0, 1));
        assert_eq!(User::find(&db, author.id.unwrap()).await.unwrap().karma, -1);

        remove_story_vote(&db, &voter, story_id).await.unwrap();
        let after = Story::find(&db, story_id).await.unwrap();
        assert_eq!(after.score, 0);
        assert_eq!(User::find(&db, author.id.unwrap()).await.unwrap().karma, 0);
        assert_eq!(Vote::count(&db).await.unwrap(), 0);
    }
}
