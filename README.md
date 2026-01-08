# Alert Webhook for Grafana

## 说明
本项目后端提供 Webhook 负责接收并处理来自 Grafana 的模板化警报通知（要求 Grafana 版本高于 12.0，支持 JSON 格式模板）、维护每个监控项的警报状态并通过 GPIO 控制树莓派的继电器模块（连接声光报警模块）。前端 Web 提供监控项的实时状态显示和历史警报记录查询，支持通过前端控制每个监控项是否接收警报通知。

## 快速开始

本地开发模式运行：

```bash
# 启动后端
cargo run

# 启动前端
cd frontend
npm run dev -- --host 0.0.0.0
```

配置说明
- 运行时配置文件位于 [configuration/base.yaml](configuration/base.yaml)。
- 后端监听端口由 [configuration/base.yaml](configuration/base.yaml) 中的 `webhook_port` 指定（默认 6666）。

后端主要 API
- `GET /healthz` — 服务健康与外部数据源可达性。
- `GET /api/status` — 列出所有监控项当前状态与统计。
- `GET /api/items/{name}/alerts` — 获取某监控项的告警历史。
- `POST /api/items/{name}/alerts/resolve` — 将该项最近未解决的告警标记为已解决。
- `POST /api/items/{name}/activate` / `POST /api/items/{name}/inactivate` — 启用/禁用该监控项。
- `POST /api/webhook` — 接收告警推送（支持 message 字段为 stringified JSON），示例 payload 见源码路由实现。
