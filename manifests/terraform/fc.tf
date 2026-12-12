# ============================================================
# provider（qtadmin 数据面骨架）—— 阿里云 FC 3.0 容器部署
#
# 服务本体只提供 GET /healthz 与 GET /me；身份判定不本地化，回查身份云
# （QTADMIN_API_BASE_URL 派生 /qtcloud-auth，走 toolkit 的 pkg/identity）。
# 容器端口固定 8080：服务内建默认监听 :8000，故必须显式注入 QTADMIN_ADDR，
# 否则 FC 探不到端口，实例永远不健康。
# ============================================================

# FC 默认角色：允许 FC 服务挂载弹性网卡访问 VPC（应用级）
resource "alicloud_ram_role" "fc" {
  role_name = "${local.app_name_prefix}-fc"
  assume_role_policy_document = jsonencode({
    Statement = [{
      Action    = "sts:AssumeRole"
      Effect    = "Allow"
      Principal = { Service = ["fc.aliyuncs.com"] }
    }]
    Version = "1"
  })
  description = "Function Compute 默认角色（qtadmin）"
}

resource "alicloud_ram_role_policy_attachment" "fc_vpc" {
  policy_name = "AliyunECSNetworkInterfaceManagementAccess"
  policy_type = "System"
  role_name   = alicloud_ram_role.fc.role_name
}

resource "alicloud_fcv3_function" "this" {
  function_name   = local.app_name_prefix
  description     = "qtadmin 数据面（健康检查 + 身份核对转发 qtcloud-auth）"
  runtime         = "custom-container"
  handler         = "index.handler"
  cpu             = 0.5
  memory_size     = var.fc_memory
  disk_size       = 512
  timeout         = var.fc_timeout
  internet_access = true
  role            = alicloud_ram_role.fc.arn

  custom_container_config {
    image = var.image
    port  = 8080
  }

  environment_variables = {
    QTADMIN_ADDR         = ":8080"
    QTADMIN_API_BASE_URL = var.api_base_url
  }

  tags = {
    project     = var.project
    environment = var.environment
  }
}

resource "alicloud_fcv3_trigger" "http" {
  function_name = alicloud_fcv3_function.this.function_name
  trigger_name  = "http"
  trigger_type  = "http"
  qualifier     = "LATEST"
  trigger_config = jsonencode({
    authType = "anonymous"
    methods  = ["GET", "POST", "PUT", "DELETE", "HEAD", "OPTIONS"]
  })
}
