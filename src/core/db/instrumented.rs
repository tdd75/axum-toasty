use std::sync::Arc;

use async_trait::async_trait;
use toasty::{Capability, Db, Executor, Transaction};
use toasty_core::{
    Schema,
    driver::{ExecResponse, operation::RawSql},
};
use tokio::sync::{mpsc, oneshot};

use crate::core::db::query_counter;

#[derive(Clone)]
pub struct InstrumentedDb {
    inner: Db,
}

impl InstrumentedDb {
    pub fn new(inner: Db) -> Self {
        Self { inner }
    }

    pub fn inner(&self) -> &Db {
        &self.inner
    }

    pub async fn begin_transaction(&self) -> toasty::Result<InstrumentedTransaction> {
        InstrumentedTransaction::begin(self.clone()).await
    }
}

impl From<Db> for InstrumentedDb {
    fn from(value: Db) -> Self {
        Self::new(value)
    }
}

#[async_trait]
impl Executor for InstrumentedDb {
    async fn transaction(&mut self) -> toasty::Result<Transaction<'_>> {
        self.inner.transaction().await
    }

    async fn exec_untyped(
        &mut self,
        stmt: toasty_core::stmt::Statement,
    ) -> toasty::Result<ExecResponse> {
        query_counter::increment();
        self.inner.exec_untyped(stmt).await
    }

    async fn exec_raw_sql(&mut self, raw: RawSql) -> toasty::Result<ExecResponse> {
        query_counter::increment();
        self.inner.exec_raw_sql(raw).await
    }

    fn capability(&mut self) -> &Capability {
        self.inner.capability()
    }

    fn schema(&mut self) -> &Arc<Schema> {
        self.inner.schema()
    }
}

enum TransactionCommand {
    Execute(
        Box<toasty_core::stmt::Statement>,
        oneshot::Sender<toasty::Result<ExecResponse>>,
    ),
    ExecuteRawSql(RawSql, oneshot::Sender<toasty::Result<ExecResponse>>),
    Commit(oneshot::Sender<toasty::Result<()>>),
    Rollback(oneshot::Sender<toasty::Result<()>>),
}

#[derive(Clone)]
pub struct InstrumentedTransaction {
    db: InstrumentedDb,
    commands: mpsc::Sender<TransactionCommand>,
}

impl InstrumentedTransaction {
    async fn begin(db: InstrumentedDb) -> toasty::Result<Self> {
        let (commands, mut receiver) = mpsc::channel(16);
        let (ready_tx, ready_rx) = oneshot::channel();
        let mut transaction_db = db.clone();

        tokio::spawn(async move {
            let mut transaction = match transaction_db.transaction().await {
                Ok(transaction) => {
                    let _ = ready_tx.send(Ok(()));
                    transaction
                }
                Err(error) => {
                    let _ = ready_tx.send(Err(error));
                    return;
                }
            };

            while let Some(command) = receiver.recv().await {
                match command {
                    TransactionCommand::Execute(statement, response) => {
                        let _ = response.send(transaction.exec_untyped(*statement).await);
                    }
                    TransactionCommand::ExecuteRawSql(raw, response) => {
                        let _ = response.send(transaction.exec_raw_sql(raw).await);
                    }
                    TransactionCommand::Commit(response) => {
                        let _ = response.send(transaction.commit().await);
                        return;
                    }
                    TransactionCommand::Rollback(response) => {
                        let _ = response.send(transaction.rollback().await);
                        return;
                    }
                }
            }
        });

        ready_rx.await.map_err(channel_closed)??;

        Ok(Self { db, commands })
    }

    pub async fn commit(self) -> toasty::Result<()> {
        if self.commands.strong_count() != 1 {
            return Err(toasty::Error::from_args(format_args!(
                "transaction still has multiple owners"
            )));
        }

        let (response_tx, response_rx) = oneshot::channel();
        self.commands
            .send(TransactionCommand::Commit(response_tx))
            .await
            .map_err(channel_closed)?;
        response_rx.await.map_err(channel_closed)?
    }

    pub async fn rollback(self) -> toasty::Result<()> {
        if self.commands.strong_count() != 1 {
            return Err(toasty::Error::from_args(format_args!(
                "transaction still has multiple owners"
            )));
        }

        let (response_tx, response_rx) = oneshot::channel();
        self.commands
            .send(TransactionCommand::Rollback(response_tx))
            .await
            .map_err(channel_closed)?;
        response_rx.await.map_err(channel_closed)?
    }
}

#[async_trait]
impl Executor for InstrumentedTransaction {
    async fn transaction(&mut self) -> toasty::Result<Transaction<'_>> {
        Err(toasty::Error::from_args(format_args!(
            "nested transactions are not supported by the request transaction executor"
        )))
    }

    async fn exec_untyped(
        &mut self,
        statement: toasty_core::stmt::Statement,
    ) -> toasty::Result<ExecResponse> {
        query_counter::increment();
        let (response_tx, response_rx) = oneshot::channel();
        self.commands
            .send(TransactionCommand::Execute(
                Box::new(statement),
                response_tx,
            ))
            .await
            .map_err(channel_closed)?;
        response_rx.await.map_err(channel_closed)?
    }

    async fn exec_raw_sql(&mut self, raw: RawSql) -> toasty::Result<ExecResponse> {
        query_counter::increment();
        let (response_tx, response_rx) = oneshot::channel();
        self.commands
            .send(TransactionCommand::ExecuteRawSql(raw, response_tx))
            .await
            .map_err(channel_closed)?;
        response_rx.await.map_err(channel_closed)?
    }

    fn capability(&mut self) -> &Capability {
        self.db.inner().capability()
    }

    fn schema(&mut self) -> &Arc<Schema> {
        self.db.inner().schema()
    }
}

fn channel_closed(error: impl std::fmt::Display) -> toasty::Error {
    toasty::Error::from_args(format_args!("transaction executor closed: {error}"))
}
