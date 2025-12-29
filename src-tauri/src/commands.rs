// src-tauri/src/commands.rs
use std::process::Command;

// 1. 标记冲突已解决（git add）
#[tauri::command]
pub fn git_add_resolved_files(files: Vec<String>) -> Result<String, String> {
    println!("正在标记已解决的文件: {:?}", files);
    
    for file in files {
        let output = Command::new("git")
            .args(["add", &file])
            .output()
            .map_err(|e| format!("执行 git add 失败: {}", e))?;
        
        if !output.status.success() {
            let error_msg = String::from_utf8_lossy(&output.stderr);
            return Err(format!("标记文件 {} 失败: {}", file, error_msg));
        }
    }
    
    Ok("所有冲突文件已标记为已解决".to_string())
}

// 2. 提交冲突解决（git commit）
#[tauri::command]
pub fn git_commit_conflicts() -> Result<String, String> {
    println!("正在提交冲突解决...");
    
    let output = Command::new("git")
        .args(["commit", "-m", "解决合并冲突"])
        .output()
        .map_err(|e| format!("执行 git commit 失败: {}", e))?;
    
    if !output.status.success() {
        let error_msg = String::from_utf8_lossy(&output.stderr);
        return Err(format!("提交失败: {}", error_msg));
    }
    
    let success_msg = String::from_utf8_lossy(&output.stdout);
    println!("提交成功: {}", success_msg);
    Ok("冲突解决已提交到本地仓库".to_string())
}

// 3. 推送到远程仓库（git push）
#[tauri::command]
pub fn git_push_to_remote() -> Result<String, String> {
    println!("正在推送到远程仓库...");
    
    let output = Command::new("git")
        .arg("push")
        .output()
        .map_err(|e| format!("执行 git push 失败: {}", e))?;
    
    if !output.status.success() {
        let error_msg = String::from_utf8_lossy(&output.stderr);
        return Err(format!("推送失败: {}", error_msg));
    }
    
    let success_msg = String::from_utf8_lossy(&output.stdout);
    println!("推送成功: {}", success_msg);
    Ok("已成功推送到远程仓库".to_string())
}

// 4. 组合函数：一键完成所有步骤
#[tauri::command]
pub fn complete_conflict_resolution(files: Vec<String>) -> Result<String, String> {
    // 步骤1: git add
    git_add_resolved_files(files.clone())?;
    
    // 步骤2: git commit
    git_commit_conflicts()?;
    
    // 步骤3: git push
    git_push_to_remote()?;
    
    Ok("冲突解决流程完成！文件已提交并推送到远程。".to_string())
}