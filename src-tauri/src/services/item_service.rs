use uuid::Uuid;

use crate::db::items as repo;
use crate::db::manager::DbManager;
use crate::db::models::NewItem;
use crate::dto::item::{ItemDto, NewItemDto};
use crate::error::{AppError, AppResult};

const NAME_MAX: usize = 200;
const NOTE_MAX: usize = 2_000;

/// 条目领域服务：编排连接获取、参数校验与仓储调用，命令层只做转发
pub struct ItemService<'a> {
    db: &'a DbManager,
}

impl<'a> ItemService<'a> {
    pub fn new(db: &'a DbManager) -> Self {
        Self { db }
    }

    pub async fn list_items(&self) -> AppResult<Vec<ItemDto>> {
        let pool = self.db.get_pool().await?;
        let items = repo::list_items(&pool).await?;
        Ok(items.into_iter().map(ItemDto::from).collect())
    }

    pub async fn create_item(&self, input: NewItemDto) -> AppResult<ItemDto> {
        let new_item = Self::validate(input)?;
        let pool = self.db.get_pool().await?;
        let item = repo::create_item(&pool, new_item).await?;
        Ok(ItemDto::from(item))
    }

    pub async fn delete_item(&self, id: &str) -> AppResult<u64> {
        let parsed = Uuid::parse_str(id).map_err(|e| AppError::InvalidArgument(e.to_string()))?;
        let pool = self.db.get_pool().await?;
        let affected = repo::delete_item(&pool, parsed).await?;
        Ok(affected)
    }

    /// 校验并归一化入参：trim、非空、长度上限
    fn validate(input: NewItemDto) -> AppResult<NewItem> {
        let name = input.name.trim();
        if name.is_empty() {
            return Err(AppError::InvalidArgument("名称不能为空".to_string()));
        }
        if name.chars().count() > NAME_MAX {
            return Err(AppError::InvalidArgument(format!(
                "名称不能超过 {NAME_MAX} 个字符"
            )));
        }
        let note = input.note.trim();
        if note.chars().count() > NOTE_MAX {
            return Err(AppError::InvalidArgument(format!(
                "备注不能超过 {NOTE_MAX} 个字符"
            )));
        }
        Ok(NewItem {
            name: name.to_string(),
            note: note.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dto(name: &str, note: &str) -> NewItemDto {
        NewItemDto {
            name: name.to_string(),
            note: note.to_string(),
        }
    }

    #[test]
    fn accepts_valid_input_and_trims() {
        let item = ItemService::validate(dto("  名称  ", "  备注 ")).unwrap();
        assert_eq!(item.name, "名称");
        assert_eq!(item.note, "备注");
    }

    #[test]
    fn rejects_empty_name() {
        let err = ItemService::validate(dto("   ", "备注")).unwrap_err();
        assert!(matches!(err, AppError::InvalidArgument(_)));
    }

    #[test]
    fn rejects_overlong_name() {
        let long = "a".repeat(NAME_MAX + 1);
        let err = ItemService::validate(dto(&long, "")).unwrap_err();
        assert!(matches!(err, AppError::InvalidArgument(_)));
    }
}
