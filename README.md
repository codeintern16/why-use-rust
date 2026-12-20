# Why Use Rust in IoT

我們拿一塊小板子（Raspberry Pi Pico），故意對它做兩件壞事，C 和 Rust 各做一次，看反應差在哪。

先說：這不是要證明哪個語言比較好，兩個都只是工具。

**只有 10 分鐘的話，看兩支影片就夠了**，下面四行是它們在演什麼。

## LAB 1 — 讀不該讀的位址（C）

[`lab1/`](lab1/)

程式去讀記憶體第 0 號位址。在一般電腦上會被作業系統擋下、程式當掉；在板子上沒人檢查，讀到了，繼續跑，好像沒事一樣。

## LAB 2 — 塞太多資料，控制程式（C++）

[`lab2/`](lab2/)　▶ [結果影片](https://youtu.be/EBoCZ7qpzqI)

程式用一個只能裝 8 個字的盒子收資料，又不檢查長度。我們算好要塞多少，把它「做完要回哪裡」的紀錄改掉，讓它跳去執行藏好的 `ala()`：燈恆亮，印出 flag。程式被控制了。

## LAB 3 — 讀不該讀的位址（Rust）

[`lab3/`](lab3/)

LAB 1 換 Rust 重做。直接讀，連編譯都過不了；加上 `unsafe`（「後果我自己負責」）才編得過，跑起來跟 LAB 1 一樣。Rust 逼你把危險寫出來。

## LAB 4 — 塞太多資料（Rust）

[`lab4/`](lab4/)　▶ [結果影片](https://youtu.be/APtPFQPEE6I)

LAB 2 同一包資料，換 Rust 的程式。塞到第 9 個字，Rust 發現盒子滿了，直接讓程式停下來，跳不進 `ala()`。

LAB 2 是程式被別人拿走，LAB 4 是程式自己關機。差別就這樣。

---

簡報：[Why use Rust in IoT](https://docs.google.com/presentation/d/1hPd7bXpKgFqfwt_WGJATF_ozgW1aAP-LZeoNC6v2EBM/edit?usp=sharing)

## 專案討論區

組員自領任務請去 [Issues](../../issues)。

### PPT 章節討論區

- ppt-1章節討論區：[MCU in IoT](https://github.com/codeintern16/why-use-rust/issues/10)
- ppt-2章節討論區：[Development Process of IoT](https://github.com/codeintern16/why-use-rust/issues/11)
- ppt-3章節討論區：[Memory leak problem on IoT](https://github.com/codeintern16/why-use-rust/issues/12)
- ppt-4章節討論區：[The protection of Rust](https://github.com/codeintern16/why-use-rust/issues/13)

### word報告製作區

- part1:[動機撰寫](https://github.com/codeintern16/why-use-rust/issues/2)
- part2:[專題內容撰寫](https://github.com/codeintern16/why-use-rust/issues/4)
- part3:[專題製作心得](https://github.com/codeintern16/why-use-rust/issues/5)

### 實驗討論區

- [實驗設計討論](https://github.com/codeintern16/why-use-rust/issues/7)
- [arm compiler環境建制](https://github.com/codeintern16/why-use-rust/issues/3)
