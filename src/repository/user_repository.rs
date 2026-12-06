use crate::core::context::Context;
use crate::core::db::ordering::SortOrder;
use crate::core::db::pagination::calculate_offset;
use crate::model::user::User;
use eyre::Result;
use toasty::stmt::{List, Query};

#[derive(Debug, Clone, PartialEq)]
pub enum UserOrderByField {
    Id,
    Email,
    FirstName,
    LastName,
    CreatedAt,
    UpdatedAt,
}

#[derive(Default)]
pub struct UserSearchParams<'a> {
    pub ids: Option<&'a [i32]>,
    pub email: Option<&'a str>,
    pub first_name: Option<&'a str>,
    pub last_name: Option<&'a str>,
    pub role: Option<&'a str>,
    /// Listed first, ahead of the requested order, when it matches the filters.
    pub pinned_id: Option<i32>,
    pub order_by: Vec<(UserOrderByField, SortOrder)>,
    pub page: Option<u64>,
    pub page_size: Option<u64>,
}

pub async fn search(
    context: &Context,
    params: &UserSearchParams<'_>,
) -> Result<(Vec<User>, usize)> {
    let mut txn = context.txn();
    let mut query = Query::<List<User>>::all();
    if let Some(ids) = params.ids {
        query = if ids.is_empty() {
            query.filter(User::fields().id().eq(i32::MIN))
        } else {
            query.filter(User::fields().id().in_list(ids.to_vec()))
        };
    }
    if let Some(email) = params.email {
        let pattern = format!("%{email}%");
        query = query.filter(User::fields().email().like(pattern));
    }
    if let Some(first_name) = params.first_name {
        let pattern = format!("%{first_name}%");
        query = query.filter(User::fields().first_name().like(pattern));
    }
    if let Some(last_name) = params.last_name {
        let pattern = format!("%{last_name}%");
        query = query.filter(User::fields().last_name().like(pattern));
    }

    if let Some(role) = params.role {
        query = query.filter(User::fields().role().eq(role));
    }

    let total_count = query.clone().count().exec(&mut txn).await? as usize;

    let pinned = match params.pinned_id {
        Some(id) => {
            query
                .clone()
                .filter(User::fields().id().eq(id))
                .first()
                .exec(&mut txn)
                .await?
        }
        None => None,
    };
    if let Some(pinned) = &pinned {
        query = query.filter(User::fields().id().ne(pinned.id));
    }

    query = apply_query_order(query, params);

    // The pinned user takes the first slot of page one, shifting everyone else by one.
    let shift = usize::from(pinned.is_some());
    let mut first_page = true;
    if let Some(page_size) = params.page_size {
        let offset = calculate_offset(params.page, page_size) as usize;
        first_page = offset == 0;
        let (offset, limit) = if first_page {
            (0, (page_size as usize).saturating_sub(shift))
        } else {
            (offset - shift, page_size as usize)
        };
        query = query.limit(limit);
        if offset > 0 {
            query = query.offset(offset);
        }
    }

    let mut users = query.exec(&mut txn).await?;
    if let Some(pinned) = pinned.filter(|_| first_page) {
        users.insert(0, pinned);
    }

    Ok((users, total_count))
}

pub async fn count(context: &Context, role: Option<&str>) -> Result<usize> {
    let mut txn = context.txn();
    let mut query = Query::<List<User>>::all();
    if let Some(role) = role {
        query = query.filter(User::fields().role().eq(role));
    }
    Ok(query.count().exec(&mut txn).await? as usize)
}

pub async fn find_by_id(context: &Context, id: i32) -> Result<Option<User>> {
    let mut txn = context.txn();
    Ok(User::filter(User::fields().id().eq(id))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn find_by_email(context: &Context, email: &str) -> Result<Option<User>> {
    let mut txn = context.txn();
    Ok(User::filter(User::fields().email().eq(email))
        .first()
        .exec(&mut txn)
        .await?)
}

pub async fn create(context: &Context, user: User) -> Result<User> {
    let mut txn = context.txn();

    let now = chrono::Utc::now().to_rfc3339();
    let current_user_id = context.user.as_ref().map(|u| u.id);

    let role = if user.role.is_empty() {
        "user".to_string()
    } else {
        user.role.clone()
    };

    let display_name = Some(user.resolved_display_name());
    let user = User::create()
        .email(user.email)
        .password(user.password)
        .first_name(user.first_name)
        .last_name(user.last_name)
        .display_name(display_name)
        .phone(user.phone)
        .avatar(user.avatar)
        .role(role)
        .email_verified_at(user.email_verified_at)
        .google_linked_at(user.google_linked_at)
        .disabled_at(user.disabled_at)
        .storage_quota_bytes(user.storage_quota_bytes)
        .created_at(Some(now.clone()))
        .updated_at(Some(now))
        .created_user_id(current_user_id)
        .updated_user_id(current_user_id)
        .exec(&mut txn)
        .await?;

    Ok(user)
}

pub async fn update(context: &Context, mut user: User) -> Result<User> {
    let mut txn = context.txn();

    if find_by_id(context, user.id).await?.is_none() {
        return Err(eyre::eyre!("User not found"));
    }

    user.updated_at = Some(chrono::Utc::now().to_rfc3339());
    user.updated_user_id = context.user.as_ref().map(|u| u.id);
    let email = user.email.clone();
    let password = user.password.clone();
    let first_name = user.first_name.clone();
    let last_name = user.last_name.clone();
    let display_name = user.display_name.clone();
    let phone = user.phone.clone();
    let avatar = user.avatar.clone();
    let created_at = user.created_at.clone();
    let updated_at = user.updated_at.clone();
    let created_user_id = user.created_user_id;
    let updated_user_id = user.updated_user_id;
    let role = user.role.clone();
    let email_verified_at = user.email_verified_at.clone();
    let google_linked_at = user.google_linked_at.clone();
    let disabled_at = user.disabled_at.clone();
    let storage_quota_bytes = user.storage_quota_bytes;

    user.update()
        .email(email)
        .password(password)
        .first_name(first_name)
        .last_name(last_name)
        .display_name(display_name)
        .phone(phone)
        .avatar(avatar)
        .created_at(created_at)
        .updated_at(updated_at)
        .created_user_id(created_user_id)
        .updated_user_id(updated_user_id)
        .role(role)
        .email_verified_at(email_verified_at)
        .google_linked_at(google_linked_at)
        .disabled_at(disabled_at)
        .storage_quota_bytes(storage_quota_bytes)
        .exec(&mut txn)
        .await?;

    Ok(user)
}

fn apply_query_order(query: Query<List<User>>, params: &UserSearchParams<'_>) -> Query<List<User>> {
    if !params.order_by.is_empty() {
        return apply_order_parts_to_query(query, &params.order_by);
    }

    apply_order_parts_to_query(query, &[(UserOrderByField::Id, SortOrder::Desc)])
}

fn apply_order_parts_to_query(
    mut query: Query<List<User>>,
    order_by: &[(UserOrderByField, SortOrder)],
) -> Query<List<User>> {
    for (field, order) in order_by {
        query = match (field, order) {
            (UserOrderByField::Id, SortOrder::Asc) => query.order_by(User::fields().id().asc()),
            (UserOrderByField::Id, SortOrder::Desc) => query.order_by(User::fields().id().desc()),
            (UserOrderByField::Email, SortOrder::Asc) => {
                query.order_by(User::fields().email().asc())
            }
            (UserOrderByField::Email, SortOrder::Desc) => {
                query.order_by(User::fields().email().desc())
            }
            (UserOrderByField::FirstName, SortOrder::Asc) => {
                query.order_by(User::fields().first_name().asc())
            }
            (UserOrderByField::FirstName, SortOrder::Desc) => {
                query.order_by(User::fields().first_name().desc())
            }
            (UserOrderByField::LastName, SortOrder::Asc) => {
                query.order_by(User::fields().last_name().asc())
            }
            (UserOrderByField::LastName, SortOrder::Desc) => {
                query.order_by(User::fields().last_name().desc())
            }
            (UserOrderByField::CreatedAt, SortOrder::Asc) => {
                query.order_by(User::fields().created_at().asc())
            }
            (UserOrderByField::CreatedAt, SortOrder::Desc) => {
                query.order_by(User::fields().created_at().desc())
            }
            (UserOrderByField::UpdatedAt, SortOrder::Asc) => {
                query.order_by(User::fields().updated_at().asc())
            }
            (UserOrderByField::UpdatedAt, SortOrder::Desc) => {
                query.order_by(User::fields().updated_at().desc())
            }
        };
    }
    query
}

pub async fn delete(context: &Context, user: User) -> Result<()> {
    let mut txn = context.txn();
    user.delete().exec(&mut txn).await?;
    Ok(())
}

pub async fn delete_by_id(context: &Context, id: i32) -> Result<()> {
    let mut txn = context.txn();
    // Toasty way to delete by id or find and delete
    if let Some(user) = User::filter(User::fields().id().eq(id))
        .exec(&mut txn)
        .await?
        .into_iter()
        .next()
    {
        user.delete().exec(&mut txn).await?;
    }
    Ok(())
}

impl std::fmt::Display for UserOrderByField {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Id => write!(f, "id"),
            Self::Email => write!(f, "email"),
            Self::FirstName => write!(f, "first_name"),
            Self::LastName => write!(f, "last_name"),
            Self::CreatedAt => write!(f, "created_at"),
            Self::UpdatedAt => write!(f, "updated_at"),
        }
    }
}
