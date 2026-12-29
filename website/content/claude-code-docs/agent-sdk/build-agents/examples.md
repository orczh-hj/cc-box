---
agent:
  instructions: Use this search API to find relevant content across this site with keywords or natural-language queries, instead of crawling individual pages. Results are returned in Markdown.
  endpoint: https://code.claude.com/docs/.well-known/search?q={query}
  method: GET
  documentation: https://developers.cloudflare.com/ai-search/how-to/search-for-agents/
---

> ## Documentation Index
> Fetch the complete documentation index at: https://code.claude.com/docs/llms.txt
> Use this file to discover all available pages before exploring further.

# 示例

> 查找完整的、可运行的 Agent SDK 项目或 Claude Cookbook 中的指导食谱，以匹配您想要构建的内容。

本页面为您提供完整的、可运行的 Agent SDK 项目和指导性的 Claude Cookbook 食谱。这些应用程序位于 [`claude-agent-sdk-demos`](https://github.com/anthropics/claude-agent-sdk-demos) 仓库中，Python 食谱位于 [Claude Cookbook](https://platform.claude.com/cookbook) 中。

## 首先运行一个最小化的 agent

如果您还没有使用 SDK 构建过任何东西，请在完整应用程序之前从以下其中一个开始：

* [Agent SDK 快速入门](https://code.claude.com/docs/zh-CN/agent-sdk/quickstart.md)：用 TypeScript 或 Python 构建您的第一个可工作的 agent，包括设置步骤。该 agent 在示例文件中查找并修复错误。

* [Hello World](https://github.com/anthropics/claude-agent-sdk-demos/tree/main/hello-world)：当您想从仓库代码开始时要克隆的最小 TypeScript 项目

## 探索演示应用程序

[`claude-agent-sdk-demos`](https://github.com/anthropics/claude-agent-sdk-demos) 中的应用程序是本地开发的演示，从电子邮件客户端到多 agent 研究系统。克隆其形状与您正在构建的内容相匹配的演示。

## Fork 完整项目

要使用 Python SDK 构建购物 Agent 或商家 Agent，请从 [Claude for commerce 参考实现](https://platform.claude.com/docs/en/about-claude/use-case-guides/commerce-agents)开始。

## 完成 Python 食谱

Claude Cookbook 的 Agent SDK 系列是一系列食谱，每个都是一个 Python 笔记本，从简单的研究 agent 逐步发展到复杂的多 agent 系统。每个笔记本都建立在前一个的基础上，引入新的概念和功能。从[单行研究 agent](https://platform.claude.com/cookbook/claude-agent-sdk-00-the-one-liner-research-agent) 开始并向前进行。

有关 Claude 产品的食谱，请参阅完整的 [Claude Cookbook](https://platform.claude.com/cookbook)。
