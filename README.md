# Clawsucker

局域网远程访问 OpenClaw 的代理服务。

## 功能

- HTTP API - 供外网前端调用
- WebSocket - 实时聊天
- 命令代理 - 转发给 OpenClaw CLI

## API

| Method | Path | 说明 |
|--------|------|------|
| GET | `/api/status` | OpenClaw 状态 |
| GET | `/api/agents` | Agent 列表 |
| POST | `/api/chat` | 发送聊天消息 |
| POST | `/api/config/get` | 获取配置 |
| POST | `/api/config/set` | 设置配置 |
| WS | `/ws/chat` | WebSocket 实时聊天 |

## 开发

### 规范

请先阅读开发规范：

- [~/dev-standards/SPEC_WORKFLOW.md](../dev-standards/SPEC_WORKFLOW.md) - 规格化工作流
- [~/dev-standards/CODING_STANDARD.md](../dev-standards/CODING_STANDARD.md) - 编程规范

### 构建

```bash
cargo build
cargo run
```

服务默认监听 `http://0.0.0.0:8081`

### 测试

```bash
curl http://localhost:8081/api/status
```
