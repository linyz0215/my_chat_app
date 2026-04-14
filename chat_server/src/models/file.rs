use std::path::{Path, PathBuf};

use sha1::{Digest, Sha1};

use crate::models::ChatFile;

impl ChatFile {
    pub fn new(chat_id: i64, filename: String, data: &[u8], user_id: i64) -> Self {
        let hash = Sha1::digest(data);
        Self {
            chat_id,
            filename: sanitize_filename(filename),
            hash: hex::encode(hash),
            user_id,
        }
    }

    pub fn get_path(&self, base_dir: &Path) -> PathBuf {
        base_dir.join(self.hash_to_path())
    }

    pub fn hash_to_path(&self) -> String {
        let (part1, part2) = self.hash.split_at(3);
        let (part2, _) = part2.split_at(3);
        format!(
            "{}/{}/{}/{}/{}",
            self.chat_id, self.user_id, part1, part2, self.filename
        )
    }
}

fn sanitize_filename(filename: String) -> String {
    Path::new(&filename)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty())
        .unwrap_or("file")
        .to_string()
}
