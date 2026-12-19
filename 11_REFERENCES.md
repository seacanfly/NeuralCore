# 技術參考與閱讀入口

這些資料用來支持具體機制和工程實作，不代表 NeuralCore 必須採用相同框架。參考框架可用於對照行為、建立測試或理解算法，但不應直接成為核心依賴。

## 1. Rust 記憶體模型與安全

- The Rust Programming Language — What Is Ownership?  
  https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html  
  Rust ownership 與編譯期記憶體管理基本概念。

## 2. 脈衝神經網絡與突觸可塑性

- Brian 2 — Synapses documentation  
  https://brian2.readthedocs.io/en/stable/user/synapses.html  
  介紹突觸模型、pre/post 事件及 event-driven trace 更新。
- Brian 2 — STDP example  
  https://brian2.readthedocs.io/en/stable/examples/synapses.STDP.html  
  可用於核對簡化 STDP 模型的實作方式。
- Brian 2 — Introduction to Brian, Synapses  
  https://brian2.readthedocs.io/en/stable/resources/tutorials/2-intro-to-brian-synapses.html  
  說明 STDP 時間差、trace 及事件式更新的概念。

## 3. 可擴展神經模型與關聯學習參考

- Nengo documentation  
  https://www.nengo.ai/nengo/  
  可參考 spiking／non-spiking 模型、可替換 learning rules 和不同運行後端的設計思路。
- Nengo — Learning new associations  
  https://www.nengo.ai/nengo/v3.0.0/examples/learning/learn-associations.html  
  關於在神經模型中學習輸入—輸出關聯及表示選擇性的示例。

## 4. 參考資料使用規則

- 先查官方文件和原始論文，再採用第三方教學。
- 參考實作的參數不能直接當作 NeuralCore 的最佳參數。
- 對每個算法建立自己的單元測試和 benchmark。
- 引入外部框架之前先確認授權、維護狀態、依賴樹和平台相容性。
- 任何引用的公式都要明確定義時間單位、正負號慣例和數值範圍。
