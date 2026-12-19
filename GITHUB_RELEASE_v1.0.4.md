# 星布谷地资源地图 · v1.0.4

本版仍为**外部 PSS 只读快照版**：不注入 DLL、不写游戏内存、不修改游戏文件；不包含直读后端与 AutoFish 程序。

## 下载

- GitHub Release：PetitPlanet-Resource-Map-v1.0.4-windows-x64.zip（本页附件）
- SHA256：`8c355f5e990d2c98686fe88e01298eeb2938cf775fd776ad6ce27d37f9e9ee54`
- 蓝奏云备用：https://wwapd.lanzn.com/ikdVf4k93x6b 密码：hmbh
- 蓝奏云文件与 GitHub Release ZIP 相同，SHA256 以上方为准。

## 更新摘要

- 新增鱼类真实图标与鱼影显示：按鱼种绘制原生图标，显示鱼种名称、星级、品质与炫彩描边；
- 生物筛选计数按鱼影组计算：同一鱼影组内的多个实体只计 1 个；
- 鱼类纳入生物详情、筛选、图例与右下角“未解锁 / 幻彩”提示；
- 图例支持显示/隐藏滑块；指南针下增加“点击指南针内坐标锁定视角”提示；
- 工具箱 AutoFish 仅保留“自动钓鱼”入口，点击打开 GitHub 项目页；不再内置源码与可执行文件；
- 1450/1455、权限、进程内存、worker 超时、PSS 释放失败等错误增加详细资源日志、错误码、worker 阶段与 traceback；
- 保持 PSS-only 抓取路径与一次性 worker。

## 说明

- 单次 PSS 克隆所需的提交内存仍可能超过系统余量；本版增加详细日志，不等于根治 1450/1455；
- 1450/1455 相关数据见 state/capture-failures.jsonl 与 state/capture-resources.jsonl；
- 启动器“下载完整日志”会包含这些日志。

