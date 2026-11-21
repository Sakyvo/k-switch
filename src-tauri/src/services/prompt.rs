use crate::app_config::AppType;
use crate::error::AppError;
use crate::prompt_files::{
    prompt_file_path, read_global_prompt_file, save_global_prompt_file, GlobalPromptFileSnapshot,
};

pub struct PromptService;

impl PromptService {
    pub fn read_global_file(app: AppType) -> Result<GlobalPromptFileSnapshot, AppError> {
        read_global_prompt_file(&prompt_file_path(&app)?)
    }

    pub fn save_global_file(
        app: AppType,
        content: &str,
    ) -> Result<GlobalPromptFileSnapshot, AppError> {
        save_global_prompt_file(&prompt_file_path(&app)?, content)
    }
}
