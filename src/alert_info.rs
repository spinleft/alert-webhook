/*
 * @Author: spinleft spinleftgit@gmail.com
 * @Date: 2025-11-11 18:21:17
 * @LastEditors: spinleft spinleftgit@gmail.com
 * @LastEditTime: 2025-11-11 19:13:32
 * @FilePath: \alarm-webhook\src\alert_info.rs
 * @Description: 
 * 
 * Copyright (c) 2025 by ${git_name_email}, All Rights Reserved. 
 */
struct AlertInfo {
    pub alert_name: String,
    pub alert_active: bool,
    pub value: f64,
    pub last_alert_time: Option<SystemTime>,
}