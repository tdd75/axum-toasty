use std::sync::Arc;
use uuid::Uuid;

use crate::core::r#async::messaging::MessageProducer;
use crate::core::db::instrumented::InstrumentedTransaction;
use crate::model::user::User;
use crate::util::storage::Storage;

pub struct ContextBuilder {
    txn_inner: InstrumentedTransaction,
    user: Option<User>,
    session_id: Option<Uuid>,
    producer: Option<Arc<Box<dyn MessageProducer>>>,
    storage: Option<Storage>,
    locale: Option<String>,
}

impl ContextBuilder {
    pub fn user(mut self, user: User) -> Self {
        self.user = Some(user);
        self
    }

    pub fn session_id(mut self, session_id: Uuid) -> Self {
        self.session_id = Some(session_id);
        self
    }

    pub fn producer(mut self, producer: Arc<Box<dyn MessageProducer>>) -> Self {
        self.producer = Some(producer);
        self
    }

    pub fn storage(mut self, storage: Storage) -> Self {
        self.storage = Some(storage);
        self
    }

    pub fn locale(mut self, locale: impl Into<String>) -> Self {
        self.locale = Some(locale.into());
        self
    }

    pub fn build(self) -> Context {
        Context {
            txn_inner: self.txn_inner,
            user: self.user,
            session_id: self.session_id,
            producer: self.producer,
            storage: self.storage,
            locale: self.locale.unwrap_or_else(|| "en".to_string()),
        }
    }
}

#[derive(Clone)]
pub struct Context {
    txn_inner: InstrumentedTransaction,
    pub user: Option<User>,
    /// The sign-in the request's access token belongs to.
    pub session_id: Option<Uuid>,
    pub producer: Option<Arc<Box<dyn MessageProducer>>>,
    pub storage: Option<Storage>,
    pub locale: String,
}

impl Context {
    pub fn builder(txn: InstrumentedTransaction) -> ContextBuilder {
        ContextBuilder {
            txn_inner: txn,
            user: None,
            session_id: None,
            producer: None,
            storage: None,
            locale: None,
        }
    }

    pub fn txn(&self) -> InstrumentedTransaction {
        self.txn_inner.clone()
    }

    pub async fn commit(self) -> toasty::Result<()> {
        self.txn_inner.commit().await
    }

    pub async fn rollback(self) -> toasty::Result<()> {
        self.txn_inner.rollback().await
    }
}
