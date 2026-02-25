# Clawsucker MVP 规格说明

## 背景

在局域网环境下，OpenClaw Gateway 只监听本地 (127.0.0.1)，无法从其他设备访问。Clawsucker 作为代理服务，允许外网前端通过 HTTP/WebSocket 访问本地 OpenClaw。

## 目标

- 提供 HTTP API 供外网前端调用 OpenClaw
- 提供 WebSocket 代理，实现实时聊天
- 零认证（局域网可信环境）

## 功能列表

### 1. HTTP API

| Method | Path | 说明 |
|--------|------|------|
| GET | `/api/status` | 获取 OpenClaw 状态 |
| GET | `/api/agents` | 获取 Agent 列表 |
| POST | `/api/chat` | 发送聊天消息 |
| POST | `/api/config/get` | 获取配置 |
| POST | `/api/config/set` | 设置配置 |

### 2. WebSocket

| Path | 说明 |
|------|------|
| `/ws/chat` | 实时聊天代理，透传到 OpenClaw Gateway |

## 技术实现

- **框架**: Axum 0.7
- **WebSocket**: tokio-tungstenite
- **CLI 调用**: std::process::Command

## 验收标准

- [x] GET /api/status 返回 OpenClaw 运行状态
- [x] GET /api/agents 返回 Agent 列表
- [x] POST /api/chat 能发送消息并获取回复
- [x] POST /api/config/get 能获取配置
- [x] POST /api/config/set 能设置配置
- [x] /ws/chat 能透传 WebSocket 消息到 Gateway

## 风险

- 无认证，局域网外可能有安全风险
- 暂无单元测试
