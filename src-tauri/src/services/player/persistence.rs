use super::{Engine, Library, Queue, Result, Status};
use rusqlite::OptionalExtension;

pub(super) fn load(library: &Library, default_volume: u8) -> Result<(Queue, u32, u8)> {
    let db = library.write()?;
    let saved = db
        .query_row(
            "SELECT orders,cursor,repeat_mode,position_ms,volume FROM queue_state JOIN queue_orders USING(id) WHERE id=1",
            [],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get(1)?,
                    r.get::<_, String>(2)?,
                    r.get(3)?,
                    r.get(4)?,
                ))
            },
        )
        .optional()?;
    let (queue, position, volume) = if let Some((orders, cursor, mode, position, volume)) = saved {
        let queue = Queue {
            orders: serde_json::from_str(&orders)?,
            cursor,
            repeat: serde_json::from_str(&mode)?,
        };
        if !queue.entries().is_empty() && queue.current().is_none() {
            return Err("Invalid queue cursor".into());
        }
        (queue, position, volume)
    } else {
        (Queue::default(), 0, default_volume)
    };
    let override_volume = db.execute("DELETE FROM settings WHERE key='next_volume'", [])? != 0;
    Ok((
        queue,
        position,
        if override_volume {
            default_volume
        } else {
            volume
        },
    ))
}

impl Engine {
    pub(super) fn save(&self, structural: bool) -> Result<()> {
        let mode = serde_json::to_string(&self.queue.repeat)?;
        let values = (
            self.queue.cursor,
            mode,
            if self.state.status == Status::Stopped {
                0
            } else {
                self.state.position_ms
            },
            self.state.volume,
        );
        if structural {
            let orders = serde_json::to_string(&self.queue.orders)?;
            let mut db = self.library.write()?;
            let tx = db.transaction()?;
            tx.execute(
                "INSERT OR REPLACE INTO queue_orders (id,orders) VALUES (1,?)",
                [orders],
            )?;
            tx.execute(
                "INSERT OR REPLACE INTO queue_state
                (id,cursor,repeat_mode,position_ms,volume) VALUES(1,?1,?2,?3,?4)",
                values,
            )?;
            tx.commit()?;
        } else {
            self.library.write()?.execute("UPDATE queue_state SET cursor=?1,repeat_mode=?2,position_ms=?3,volume=?4 WHERE id=1",values)?;
        }
        Ok(())
    }
}
