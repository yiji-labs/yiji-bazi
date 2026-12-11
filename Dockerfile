FROM node:22-alpine

# Install the published zero-native-dependency WASM MCP server globally.
RUN npm install -g yiji-bazi-mcp

ENTRYPOINT ["yiji-bazi-mcp"]
