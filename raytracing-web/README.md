# Ray Tracing Web 应用

## 不使用 Trunk 的启动方式

### 方法 1：使用构建脚本（推荐）

```bash
# 1. 构建 WebAssembly
./build.sh

# 2. 启动本地服务器
./serve.sh
```

### 方法 2：手动步骤

#### 步骤 1：构建 WebAssembly

```bash
wasm-pack build --target web --out-dir pkg
```

#### 步骤 2：启动 HTTP 服务器

选择以下任一方式：

**使用 Python 3：**
```bash
python3 -m http.server 8000
```

**使用 Python 2：**
```bash
python -m SimpleHTTPServer 8000
```

**使用 PHP：**
```bash
php -S localhost:8000
```

**使用 Node.js serve：**
```bash
npx serve . -p 8000
```

**使用 Node.js http-server：**
```bash
npx http-server . -p 8000
```

#### 步骤 3：访问页面

在浏览器中打开：`http://localhost:8000`

## 注意事项

1. **必须使用 HTTP 服务器**：不能直接用 `file://` 协议打开，因为 WebAssembly 需要 HTTP/HTTPS
2. **CORS 问题**：本地服务器不会有 CORS 问题
3. **端口冲突**：如果 8000 端口被占用，可以改用其他端口（如 8080、3000 等）

## 开发流程

```bash
# 1. 修改代码后重新构建
./build.sh

# 2. 刷新浏览器即可看到更新
```

