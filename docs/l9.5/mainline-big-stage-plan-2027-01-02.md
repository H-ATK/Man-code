# Man Gate-L 语言清单 · 大环节阶段计划（1 轮 = 1 整个大环节）

> 用户 2027-01-02 指令：每轮必须直接跑完一个完整大环节（完整 GL 项/大章/阶段），
> 直到整个语言清单全部写完并收口；上下文压缩不结束本轮，极限时干净提交+写续点，
> 下一轮继续同一大环节。本文件只作主线工作划分，不改清单范围/顺序；Lead 文件由 Lead 维护。

## 阶段（≤40；每轮推进 1 个，完成后再下一个）

1. GL-11a：非标量 const 泛型参数（`const E: P`/`const E: K`：解析、聚合池/稳定键、const fn 实参/默认值/返回、泛型类型实参、顶层 const 别名、字段/match、类型不匹配诊断）——**本轮收口（47b7b2cbb）**
2. GL-11a：`Vec` owned 消费式 for-each（`for x in v` / Box<Vec<T>> 值遍历逐元素移出、break/转存/自动 Drop；`vec_len` 清空）——**本轮收口**
3. GL-11a 收尾：const 泛型与用户 trait bound/coherence 交互；OQ-U-09 余项（`v[i]` owned 元素 move、条件分支流敏感 move、tombstone）
4. GL-04a：Drop trait、pattern binding、泛型 move、panic=abort 规则
5. GL-04c：剩余项
6. GL-04d：剩余项
7. GL-04f：余项（元组/结构体模式 match 等）
8. GL-08：Man std 模块、其余 `E-PLATFORM-*`、`try_*`/OOM 注入、ISS-02 接入
9. GL-11b：NLL/借用精度（GAP-29）
10. GL-11c：系统服务标准库（`Box`/`HashMap`/std/allocator/TLS/threads/async）
11. GL-11d：真实硬件/性能/独立验证（x86_64/UEFI/Cortex-M/SBC）
12. GL-11e：调试/测试/工具链（DAP 多帧/CFI/变量/panic 帧、`lanc test`、CI/Linux、full 安装包）
13. GL-11f：SMP/内存模型/ISR/DMA/IOMMU
14. GL-11g：Cap/UserPtr/撤销/地址空间
15. GL-11h：FFI/ABI/host std/PlatformSpec/allocator/C 库链接
16. GL-11i：Drop/RAII/panic=abort 收口（与 GL-04a 合并验收）
17. GL-11j：编译器正确性 GAP-25（conformance/探测/差分/跨目标/真实目标/独立评审）
18. GL-11k：稳定/ABI/edition（GL-10 收口）
19. GAP-03：ISR/并发内存模型与优先级/锁序收口
20. GAP-07：Cap/UserPtr/撤销收口
21. GL-01：glibc/工具链边界收口
22. GL-05：参考手册补全与收口
23. GL-06：契约生成/文档收口
24. GL-07：手册示例/dogfood 收口
25. GL-09：计划清单项收口
26. GL-10：稳定/edition/ABI 收口
27. COMMON-01：license/审计/运行态观察证据收口
28. OQ-U-08：线程/SpinLock/Mutex/Once/SMP/litmus/HB 借用/优先级/锁序
29. 最终验证：D91 全量门（构建/check/自包含工具链）
30. 最终验证：完整 conformance/差分/probes
31. 最终验证：全量 QEMU/跨目标/真机
32. 最终验证：CI/性能/独立复核/verify/L2/文档验收收口
33. 最终验证：外部人工审计/试用/用户决策项（仅剩外部依赖时等待）
34-40. 预留：上述大环节中发现的新缺口/回归修复/用户新增决策

## 当前进度

- 第 2 轮（当前）：阶段 1（非标量 const 泛型参数）实现+测试+规范+提交推送已完成。
- 下一轮：阶段 2（GL-11a `Vec` owned 消费式 for-each / OQ-U-09）。
- 约束不变：D514 轻量自检；D517 只提交自有文件；D524 教程后置；不关 Gate/GL/IR；P0 不 waiver；不称 clean；不发布。
