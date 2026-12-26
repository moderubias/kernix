# Kernix 0.13.x — аудит API, скорости и памяти

> Это исторический срез 0.13.x до подготовки 0.14. В [версии 0.14](API-0.14.md)
> появились SVD, симметричное собственное разложение, CG и отдельный
> крейт Vulkan с повторным использованием результата. Текущие проверки
> приведены в [отчёте о выпуске](QA-0.14.0.md).

**Вывод.** Удобнее всего решать плотные задачи через prelude и сохранять
фактор для повторных правых частей. Основная трудность — предсказать временную
память и стоимость преобразования представлений. Наибольший измеренный
выигрыш дают обработка нескольких правых частей и свёртка соседних осей.
Для одиночной малой матрицы на проверенном хосте предпочтителен CPU.

[Изменения](#что-изменилось-в-рабочем-дереве) · [Потери](#где-остались-потери) ·
[Vulkan](#когда-использовать-vulkan) · [Удобство API](#оценка-удобства) ·
[Исследования](#исследования-и-применимость) · [Архив](#все-сценарии-релиза)

## Как читать результаты

Проверены 77 архивов raw.json, 8362 записи, из них 207 в старой схеме.
Отдельно приведены данные для каждого из 51 сценария [0.13.1-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-final/DETAILS.md).
Из 46 с конкурентами 14 дали Kernix минимальную медиану или ничью. Это счёт
сценариев, не рейтинг библиотек. Размеры, хосты, число потоков, границы таймера
и конкуренты менялись. Ранние валидаторы могли пропустить NaN, см.
[методику](BENCHMARKING.md). Архивы не усреднялись между машинами.
Таблицы используют задержку отдельного вызова после прогрева. Пик относится
к дополнительным запрошенным байтам Rust, исключает входы, кэш аллокатора,
стек, память драйвера и не равен RSS.

## Что изменилось в рабочем дереве

Сравнение с точным тегом v0.13.1 на одной Linux VM с AMD EPYC 9534.
Выполнены 323 пары запусков в отдельных процессах для 51 сценария. В каждом
процессе измерено 256 вызовов после прогрева. Замеры Rust-аллокатора выполнены
отдельными сборками. [Все p50, p95 и потери](../benchmarks/audit-0.13.1/comparison.tsv),
[исходные измерения, исходники и методика](../benchmarks/audit-0.13.1/README.md).
Это локальная проверка оптимизаций на общей машине. Архивные абсолютные
времена на других хостах нельзя использовать для вычисления ускорения.

| Сценарий | p50 до → после, мкс | Изменение по парам | Выиграно пар | Пик до → после, КиБ |
|---|---:|---:|---:|---:|
| Холецкий 256×64 f64, готовый фактор | 1737,868 → 532,077 | −68,6% | 9/9 | 128 → 128 |
| Холецкий 512×128 f64, готовый фактор | 12864,447 → 4315,74 | −65,7% | 9/9 | 512 → 512 |
| LU 256×64 f64, готовый фактор | 1697,609 → 591,418 | −65,4% | 9/9 | 256 → 128 |
| tensordot 16×32×8 и 32×8×16 f64 | 74,602 → 18,939 | −70,9% | 9/9 | 2,115 → 2,115 |
| GEMM 32×32 f64 | 2,954 → 2,073 | −26,4% | 8/9 | 24 → 8 |
| 4× GEMM 16×32×16 f32 | 1,302 → 1,433 | −4,9% | 5/9 | 4,008 → 4,008 |
| 4× GEMM 16×32×16 f64 | 2,043 → 1,913 | −10,0% | 6/9 | 8,008 → 8,008 |
| Обновление Холецкого 256 f64 | 235,287 → 138,439 | −40,5% | 9/9 | 514 → 514 |
| Вычитание ранга 1 из SPD 256 f64 | 203,731 → 131,369 | −32,5% | 9/9 | 514 → 514 |
| CSR×вектор 2048 f64 | 18,849 → 18,028 | −12,7% | 7/9 | 16 → 16 |
| CSR×плотная 512×32 f32 | 29,805 → 19,499 | −29,9% | 8/9 | 64 → 64 |
| CSR×плотная 512×32 f64 | 33,181 → 34,312 | +3,3% | 4/9 | 128 → 128 |

Для времён взята медиана p50 отдельных процессов. Для изменений взята
медиана отношений p50 внутри каждой пары. Из-за разного порядка вычислений
проценты могут отличаться от отношения двух приведённых медиан.

* Векторизация [треугольной подстановки](../crates/kernix-ops/src/linalg/triangular.rs)
  идёт по независимым RHS. Четыре коэффициента используют одну загрузку и
  запись текущего элемента. При ширине от 16 на x86-64/std после проверки
  AVX компилятор генерирует 256-битные операции. Для f64 [проверены vmulpd
  и vsubpd с YMM](../benchmarks/audit-0.13.1/simd.txt). Скалярный порядок вычитаний сохранён. [Тесты](../crates/kernix-ops/tests/solve_many.rs)
  сравнивают f32 и f64 побитово с отдельными столбцами, включая F-порядок.
* Проверки конечности плотных и разреженных данных теперь группируют до
  256 значений. На x86-64/std с AVX2 предикаты вычисляются параллельно.
  NaN и обе бесконечности проверены на границах и внутри блоков. Досрочный
  выход возможен после проверки блока. Отказ от поэлементного ветвления
  особенно полезен при повторных проверках в обновлении Холецкого.
* [LU](../crates/kernix-ops/src/linalg/lu.rs) записывает строки сразу в нужном
  порядке. Резервирование памяти проверяется до заполнения. В замере осталась
  одна аллокация вместо двух. Пустые правые части обход не запускают.
* [tensordot](../crates/kernix-ops/src/ops/linalg_extra.rs) для соседних
  сворачиваемых осей в плотных C-данных обходится без упаковки. При ширине
  от четырёх и k > 1 соседние выходы читают одну строку правого операнда.
  Число клонирований и порядок по k сохранены.
* Для [малого GEMM](../crates/kernix-ops/src/ops/small_gemm.rs) добавлен
  специальный путь 32×32 и 16×32 на 32×16 с AVX2/FMA по четыре строки.
  [Ранее отвергнутый широкий диапазон](QA-0.11.1.md) прямоугольных матриц
  не включался. У самого ядра нет временных аллокаций. Публичный вызов
  в замере всё ещё делает две аллокации с учётом результата.
* В CSR×CSR адаптирован проход по срезу для Clippy 1.100. Очередь сохраняет
  абсолютный индекс записи для одинакового порядка при совпадении столбцов.

### Где остались потери

По [95%-м интервалам](../benchmarks/audit-0.13.1/intervals.tsv) для медианы
отношений внутри пар результат ниже единицы в 14 случаях, выше в 2,
в остальных 35 направление не определено. Использовано 10 000 повторных
выборок пар процессов. Поправки на множество сравнений нет. При пяти парах
интервалы особенно чувствительны к фоновой нагрузке. Это наблюдения для
конкретных бинарников, причинность для неизменённых операций не установлена.

Медианное отношение превышает единицу в 14 сценариях из 51. Ниже все эти
случаи, в том числе малые изменения. Столбцы с границами показывают отношение
нового времени к прежнему. Их нельзя интерпретировать как p95 вызова.

| Сценарий | Медиана | Нижняя | Верхняя |
|---|---:|---:|---:|
| training_shared_backward_64x32_f64 | 1.14466 | 0.72832 | 1.64766 |
| parallel_matmul_into_128_f32 | 1.10974 | 0.85496 | 1.22484 |
| qr_256x64_f64 | 1.09765 | 1.01898 | 1.26606 |
| matmul_128_f32 | 1.08046 | 0.79342 | 1.23726 |
| matmul_64_f32 | 1.06728 | 0.71337 | 1.44952 |
| matmul_128_f64 | 1.06125 | 0.94566 | 1.11702 |
| softmax_256x64_f64 | 1.04172 | 0.98729 | 1.50099 |
| training_record_2x4x8x4_f64 | 1.04008 | 0.66481 | 1.79066 |
| sparse_product_256_f64 | 1.03851 | 0.74829 | 1.17254 |
| sparse_matmul_512x32_f64 | 1.03319 | 0.75931 | 1.18695 |
| pivoted_qr_256x64_f64 | 1.02212 | 0.91126 | 1.12966 |
| matmul_transposed_128_f64 | 1.01823 | 0.97949 | 1.06003 |
| matmul_sum_backward_32x16x8_f64 | 1.01722 | 1.01394 | 1.10321 |
| solve_cholesky_128x1_f64 | 1.00605 | 0.85361 | 1.21405 |

В основном прогоне интервал целиком выше 1 для QR 256×64 (+9,8%)
и matmul_sum_backward (+1,7%). В [отдельной проверке на логическом CPU 2](../benchmarks/audit-0.13.1/confirm.tsv)
с 12 новыми парами для каждого случая QR дал −3,9%, а backward +5,1%
при интервале от 0,755 до 1,343. Поэтому стабильное замедление на обоих
CPU не подтверждено. Для shared backward медиана хуже в обоих прогонах,
но интервалы включают единицу. Это приоритет повторной проверки на
выделенной машине.

На промежуточной сборке выявились потери в CSR и пакетном GEMM. После
[повторной проверки](../benchmarks/audit-0.13.1/intermediate/recheck.tsv)
проверка конечности была векторизована, а для 16×32 на 32×16 зафиксирован
размер плитки. [Три варианта на другом CPU](../benchmarks/audit-0.13.1/intermediate/refine.tsv)
сравнивались отдельно. Их выборки не подмешивались к итоговым.

## Когда использовать Vulkan

В [отдельном экспериментальном пакете](../crates/kernix-vulkan/README.md)
реализованы существующие Device и MatmulDevice для f32. Используется
[wgpu 25](https://docs.rs/crate/wgpu/25.0.2) с Vulkan и WGSL. Rust управляет
устройством и буферами, вычисления выполняет шейдер. Публичный интерфейс трёх
основных крейтов не менялся. Адаптеры CPU исключены.

На Intel Graphics ADL GT2 проверены неполные плитки, цепочка умножений,
пустая ось, неверное расположение, размерности и чужой контекст. Для одной
плитки 32×32 группа из 16×16 потоков использует две области по 2 КиБ и по
четыре аккумулятора на поток. При доступной функции MAPPABLE_PRIMARY_BUFFERS
на встроенной графике можно отобразить сам буфер. На других устройствах
предусмотрен промежуточный буфер. Дискретная карта не тестировалась.

**Медианы в миллисекундах** из [последнего прогона](../benchmarks/audit-0.13.1/vulkan.csv).
Время включает ожидание результата. В среднем столбце GPU входы уже на
устройстве. Полный цикл включает копирование входов, передачу и чтение.
Инициализация устройства, компиляция шейдера и три прогрева вынесены за таймер.

| Квадрат f32 | CPU, один поток | GPU, входы на устройстве | GPU, полный цикл |
|---|---:|---:|---:|
| 64 | 0,007 | 0,251 | 7,337 |
| 128 | 0,046 | 0,400 | 5,920 |
| 256 | 0,359 | 1,471 | 7,717 |
| 512 | 3,018 | 5,407 | 12,702 |
| 1024 | 90,906 | 42,274 | 78,130 |

В [пилотном прогоне](../benchmarks/audit-0.13.1/vulkan-pilot.csv) при 1024
получилось 34,032 / 23,965 / 36,925 мс. Разброс заметен даже у CPU.
В обоих случаях 1024 выигрывает при готовых входах на GPU, для полного
цикла направление меняется. На 1024 p95 полного цикла составил 233,7 мс
против 109,7 мс на CPU в последнем прогоне. Не задавайте общий порог по одному устройству.
На каждом размере проверены все элементы до замера. Максимальная абсолютная
ошибка GPU относительно последовательной версии составила 5,73×10⁻⁶ или
меньше на этих входах. При 1024 только две входные матрицы и результат
занимают 12 МиБ, не считая хостовых копий и драйвера. GPU-пик не измерялся.
Нет поддержки f64, батчей, разложений и автоматического дифференцирования
на этом устройстве через новый пакет.

## Оценка удобства

Это экспертный разбор публичных сигнатур, примеров и тестов потребителя.
Интервью и измерения времени освоения не проводились. Порог входа низкий
для небольших плотных задач. Самая трудная часть — заранее понять стоимость
операции над представлением и выбрать между несколькими корректными путями.

1. **Самая частая развилка — однократное или повторное решение.** Функция
   `solve` удобна для первого результата. Для одного A и множества B стоит
   показывать рядом два варианта с сохранённым фактором и с объединёнными
   столбцами. Именно этот сценарий проверен ниже. Матрица [n, r] содержит
   r правых частей, а [r, n] меняет задачу.
2. **Для контроля затрат нужно связать разрозненные подсказки.**
   [CpuExecutor::matmul_into](../crates/kernix-ops/src/execution.rs) требует
   ранг 2, плотный C-порядок и точный размер выхода. При немонотонных
   strides сначала оцените обычный matmul. Для воспроизводимости есть
   matmul_reference и with_ordered_matmul(true). Пример калькуляции для
   результата 512×128 f64 даёт 512 КиБ только на выход. Сравнивать расход
   с этим минимумом проще, чем с общим RSS.
3. **Уточнять численную политику до выбора функции.** Для больших сокращений
   различаются sum_all, sum_sequential_all и sum_compensated_all. Для осей
   важны keepdims и отрицательный индекс. Предлагаемый тест документации —
   вход [2,3], ось -1, оба значения keepdims, плюс NaN и пустая ось. Сверять
   [контракты](NUMERICS.md), не переносить поведение softmax на GEMM.
4. **Разделить виды ошибок в пользовательских примерах.** Ошибки размеров
   исправляются на границе ввода. Singular и NotPositiveDefinite требуют
   проверки предпосылок алгоритма. NonFinite может означать переполнение
   промежуточного значения. При диагностике сохраняйте форму, dtype и
   индекс pivot. Автоматически добавлять регуляризацию опасно для смысла задачи.
5. **Показывать границы библиотеки.** На момент аудита 0.13 в API отсутствовали
   SVD, собственного разложения симметричных матриц или итерационных решателей
   CG/GMRES. Для PCA, спектральных методов и больших разреженных систем это
   ограничения выбора библиотеки. Приоритет после снятия [заморозки API](API-STABILITY.md)
   стоит определять по задачам потребителей. Для текущей версии наиболее
   полезно документировать переиспользование буферов и границы поддержки VJP.

Верификация путей опирается на [тесты фасада](../crates/kernix/tests),
[потребителя без std](../crates/kernix/tests/fixtures/no_std_workflow.rs),
[проверку документации](../tools/check_doc_examples.py) и [контракты основных
сценариев](API-ERGONOMICS.md). Публичные API, список функций Cargo и значения
по умолчанию трёх крейтов сохранены.

## Путь пользователя

| Задача | Что работает | Где легко ошибиться и что делать |
|---|---|---|
| Начать | [prelude](../crates/kernix/src/lib.rs) содержит литералы, solve, Lu, Qr и Cholesky | Для zeros укажите Tensor::<f32>, для литералов — суффикс первого числа. Конструкторы и макросы возвращают Result. Для CpuExecutor, Device и sum_compensated_all нужны явные импорты. |
| Выбрать операцию | mul и matmul явно разделены | Проверяйте размерность результата для векторов и broadcasting. Проверка только numel не обнаружит перепутанные оси. |
| Передать данные | from_values принимает владение Vec, from_rows удобен для небольших констант | Для крупных runtime-матриц не собирайте вложенный массив на стеке. Kahen и Kotei нужны для явного контроля формы. |
| Использовать view | Layout проверяет доступный диапазон, есть отрицательные шаги и порядок F | storage_slice показывает физическую память. Для логического порядка используйте get или итератор. Для повторных умножений измерьте однократное уплотнение с учётом времени копии. |
| Решить систему | Ошибки содержат pivot или координаты, есть residual_norm и диагностика обусловленности | Для повторных RHS сохраните фактор. Для SPD используйте Cholesky, для общего квадрата Lu, для высокой матрицы полного столбцового ранга QR, при сомнительном ранге PivotedQr. Малая невязка сама по себе не гарантирует точность решения. |
| Управлять памятью | Есть matmul_into и CpuExecutor | Повторно используйте выход и пул. В архиве parallel_matmul_into_64_f64 требует 98304 байт временной памяти. Суффикс into не гарантирует нулевых аллокаций. |
| Выбрать CSR | [Matrix::from_tensor](../crates/kernix-ops/src/sparse/matrix.rs) сравнивает объём полезных данных | Для известной структуры начинайте с CSR или triplets. Автовыбор сканирует весь вход, плотный буфер и CSR могут временно сосуществовать. Учитывайте число повторных операций. |
| Обучать | Tape, checkpoint и примеры доступны через фасад | Сверяйте поддержку производной по [матрице](AUTOGRAD-COVERAGE.md). Измеряйте запись, backward и шаг отдельно. У маленькой модели уже 23 аллокации в backward. |
| Перенести | CPU, no_std + alloc, выбор потоков и непрозрачный буфер разделены | Ошибки backend обрабатывайте явно. Время передачи и синхронизации включайте в одноразовые измерения. |

Минимальная проверка для повторного решения с тем же фактором

```rust
use kernix::prelude::*;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let a = matrix![4.0f64, 1.0; 1.0, 3.0]?;
    let factor = Cholesky::factor(&a)?;
    for b in [tensor![1.0, 2.0]?, tensor![2.0, 1.0]?] {
        let x = factor.solve(&b)?;
        assert!(residual_norm(&a, &x, &b)? < 1e-14);
    }
    Ok(())
}
```

## Выводы по исходному коду

* [TRSM](../crates/kernix-ops/src/linalg/triangular.rs) вычитает вклад одной
  строки сразу из всех RHS. Вдоль k есть зависимость, вдоль RHS её нет.
  В [Lu::solve](../crates/kernix-ops/src/linalg/lu.rs) версия 0.13.1 копирует B
  в source, затем переставляет строки в отдельный out. На 256×64 f64 вторая
  матрица стоит 131072 байта.
* [Rank-one](../crates/kernix-ops/src/linalg/cholesky_update.rs) транспонирует
  треугольник, проверяет два хвоста после каждого вращения, возвращает прежнюю
  раскладку. Стоит проверить блочный обход и объединение проверок. Сохранять
  ранний отказ при потере положительной определённости и конечности.
* [QR](../crates/kernix-ops/src/linalg/blocked_qr.rs) на 1024×256 требует
  82 аллокации. Проверить переиспользование буферов панелей и измерять
  ортогональность вместе с ошибкой реконструкции. Отдельно измерять формирование Q.
* [tensordot](../crates/kernix-ops/src/ops/linalg_extra.rs) в 0.13.1 объединяет
  соседние оси, но читает правый операнд по столбцам. Изменение обрабатывает
  соседние выходы вместе при прежнем порядке свёртки. Прямой вызов GEMM
  потребовал бы дополнительных ограничений для пользовательских типов.
* [GEMM](../crates/kernix-ops/src/ops/matmul_element.rs) уже имеет AVX2/FMA,
  NEON и библиотечные пути. Для transposed_128_f64 пик 327680 байт против
  131080 для обычного. Измерять цену упаковки на прямоугольных матрицах.
  Параллельный 128 f64 в архиве проигрывает последовательному по p50.
* У [CSR](../crates/kernix-ops/src/sparse/kernels.rs) matvec ограничен
  косвенными чтениями. Измерить равномерные и длиннохвостые строки отдельно.
  Конвертацию и вычисления вести раздельно.
* Не хватает границ dispatch ±1, холодного и повторного решения с одним
  фактором для разных ширин RHS, больших GEMV, CNN/attention, замеров энергии
  и долгоживущего рабочего набора. Один прогон без конкурента не доказывает
  лидерства. Целевой критерий для новых ядер — p50/p95, пик и ошибка на
  одинаковом наборе, включая вырожденные размеры и неблагоприятные strides.

## Исследования и применимость

Работы 2026 года ниже доступны как препринты. Результаты авторов на другом
оборудовании не используются в качестве прогнозов ускорения Kernix.

* [BRIK, декабрь 2026](https://arxiv.org/abs/2612.13422) выбирает стратегию
  повторного использования данных для SpMM по структуре матрицы и стоимости
  обмена. Пятидиагональная матрица из harness недостаточна для выбора такого
  алгоритма. Сначала нужны измерения на графах с разными распределениями
  длин строк, с учётом времени перестройки и её пика памяти.
* [ExaGEMM, июль 2026](https://arxiv.org/abs/2607.14622) исследует совместный
  выбор реализации и расширений SIMD для низкобитного инференса. Проверка
  вместимости регистров полезна и в f32/f64. Эффект аппаратных расширений
  нельзя приписывать обычному AVX2. Квантизация изменила бы смысл операций.

* [Параллельный TRSM](https://arxiv.org/abs/1612.01855) рассматривает
  компромисс между обменом данными и работой с обратными блоками. Здесь
  важен локальный повторный доступ к RHS. Явное обращение блоков поменяло
  бы округление, дополнительную память и поведение плохо обусловленных систем.
* [MRCQR, 2026](https://arxiv.org/abs/2606.18411) использует случайное
  предобусловливание и смешанную точность для высоких узких матриц на GPU.
  Нужны отдельные испытания при потере ранга до замены Householder.
* [EmuGEMM, 2026](https://arxiv.org/abs/2606.25453) объединяет операции
  эмуляции точности на Hopper/Blackwell. На доступном Intel GPU нет таких
  Tensor Cores. Переносимый приём — повторное использование плиток без
  записи промежуточных произведений в глобальную память.
* [FlashAttention-4, 2026](https://arxiv.org/abs/2603.05451) балансирует
  вычисления, обмен и специальные функции на Blackwell. Для Kernix полезен
  будущий отдельный тест attention с маской и backward. Существующий softmax
  имеет самостоятельный контракт для особых значений, заменять его
  приближённой экспонентой на основе чужих замеров рискованно.

## Проверки и ограничения

[Протокол проверок](../benchmarks/audit-0.13.1/verification.txt) включает
590 прошедших тестов с обычными функциями и 596 со всеми при подсчёте
вместе с doctest. Проверены fmt, Clippy, rustdoc, Rust 1.86, сборки без
std для wasm32, i686, aarch64 и совместимость трёх крейтов с v0.13.0
при всех и отключённых по умолчанию функциях. Пример решения выше проверен
как внешний потребитель. В исходном манифесте Cargo 1.100 предупреждает
о неиспользуемой зависимости рабочего пространства criterion.

Проверки CI воспроизведены на Linux, Python-наборы запускались отдельно.
Исходный Clippy 1.100 ругался на диапазон индексов CSR, после правки прошёл.
Не выполнялись нативные прогоны macOS, Windows, ARM, CUDA и Metal. Успешная
кросс-компиляция не проверяет производительность этих машин. Пакет Vulkan
не включён в стандартный CI. Для GPU требуются рабочий драйвер и явный
запуск аппаратного теста. Числа отражают конкретные задачи и версии сборок.

## Все сценарии релиза

Последний столбец — p50 Kernix / лучший иной p50. Значение выше 1 означает
отставание. Внутренние альтернативы вроде kernix-dense тоже учитываются.

| Сценарий | p50 мкс | p95 мкс | Аллокации | Пик Б | Соперник | Отношение |
|---|---:|---:|---:|---:|---|---:|
| cholesky_factor_128_f64 | 411.36 | 509.49 | 1 | 131072 | faer | 3.10 |
| cholesky_factor_256_f64 | 1813.70 | 2285.81 | 49 | 645120 | faer | 2.51 |
| cholesky_factor_512_f64 | 10709.09 | 12321.05 | 161 | 2269184 | faer | 2.14 |
| cholesky_factor_64_f64 | 71.88 | 79.09 | 2 | 33280 | faer | 2.52 |
| cholesky_rank_downdate_256_f64 | 415.25 | 443.08 | 3 | 526336 | nalgebra | 4.88 |
| cholesky_rank_update_256_f64 | 415.77 | 454.19 | 3 | 526336 | nalgebra | 5.11 |
| cholesky_rank_update_512_f64 | 2664.44 | 2876.70 | 3 | 2101248 | nalgebra | 4.52 |
| create_ones_64x64_f32 | 0.67 | 0.72 | 1 | 16384 | ndarray | 1.31 |
| create_zeros_64x64_f32 | 0.55 | 0.56 | 1 | 16384 | ndarray | 1.68 |
| matmul_128_f32 | 132.09 | 180.59 | 3 | 65544 | candle | 1.06 |
| matmul_128_f64 | 245.41 | 268.78 | 3 | 131080 | candle | 1.00 |
| matmul_256_f32 | 946.34 | 1151.44 | 3 | 262152 | candle | 1.01 |
| matmul_256_f64 | 1991.78 | 2120.10 | 3 | 524296 | candle | 1.04 |
| matmul_32_f64 | 5.63 | 5.76 | 3 | 24576 | ndarray | 1.12 |
| matmul_64_f32 | 16.17 | 17.80 | 3 | 16544 | candle | 0.99 |
| matmul_64_f64 | 36.02 | 54.56 | 3 | 32928 | nalgebra | 0.96 |
| matmul_ab_128_f32 | 130.90 | 142.57 | 3 | 65544 | numpy | 0.96 |
| matmul_ab_128_f64 | 245.14 | 260.12 | 3 | 131080 | numpy | 0.94 |
| matmul_batched_4x16x32x16_f32 | 3.40 | 3.52 | 3 | 4104 | candle | 0.69 |
| matmul_batched_4x16x32x16_f64 | 5.92 | 6.10 | 3 | 8200 | candle | 0.86 |
| matmul_sum_backward_32x16x8_f64 | 8.22 | 8.39 | 15 | 18376 | candle | 0.58 |
| matmul_transposed_128_f32 | 174.67 | 193.38 | 3 | 163840 | numpy | 1.34 |
| matmul_transposed_128_f64 | 405.55 | 427.39 | 3 | 327680 | numpy | 1.11 |
| min_norm_32x64_rank32_f64 | 199.38 | 218.12 | 20 | 59136 | numpy | 0.46 |
| min_norm_64x32_rank16_f64 | 154.26 | 170.78 | 20 | 74752 | numpy | 0.71 |
| parallel_matmul_into_128_f32 | 80.58 | 92.44 | 2 | 16 | — | — |
| parallel_matmul_into_128_f64 | 275.75 | 350.78 | 2 | 16 | — | — |
| parallel_matmul_into_256_f64 | 1050.76 | 2199.00 | 2 | 16 | — | — |
| parallel_matmul_into_64_f64 | 36.37 | 44.45 | 2 | 98304 | — | — |
| pivoted_qr_256x64_f64 | 1915.73 | 2224.58 | 14 | 559104 | faer | 1.21 |
| pivoted_qr_96x32_f64 | 187.96 | 264.28 | 14 | 107520 | faer | 0.73 |
| qr_1024x256_f64 | 54008.77 | 60328.41 | 82 | 7145480 | faer | 1.22 |
| qr_256x64_f64 | 1769.66 | 2087.64 | 6 | 426496 | numpy | 1.51 |
| qr_512x128_f64 | 9038.42 | 10605.72 | 49 | 2294792 | faer | 1.24 |
| qr_96x32_f64 | 163.90 | 178.64 | 6 | 82176 | nalgebra | 1.22 |
| softmax_256x64_f64 | 286.44 | 303.26 | 1 | 131072 | ndarray | 1.24 |
| solve_cholesky_128x1_f64 | 33.65 | 34.04 | 1 | 1024 | faer | 2.54 |
| solve_cholesky_256x64_f64 | 3562.79 | 4340.32 | 1 | 131072 | faer | 4.80 |
| solve_cholesky_512x128_f64 | 30237.72 | 33735.47 | 1 | 524288 | faer | 5.52 |
| solve_lu_256x64_f64 | 3859.11 | 4288.53 | 2 | 262144 | faer | 4.49 |
| sparse_auto_512_f64 | 1838.05 | 2557.21 | 4 | 2142216 | kernix-dense | 5.71 |
| sparse_matmul_512x32_f32 | 48.85 | 54.16 | 1 | 65536 | scipy | 1.11 |
| sparse_matmul_512x32_f64 | 79.95 | 115.13 | 1 | 131072 | scipy | 0.72 |
| sparse_matvec_2048_f64 | 42.92 | 48.68 | 1 | 16384 | faer | 2.66 |
| sparse_product_256_f64 | 203.18 | 230.16 | 4 | 67752 | scipy | 1.58 |
| tensordot_16x32x8_32x8x16_f64 | 121.47 | 136.95 | 9 | 2166 | numpy | 4.68 |
| training_backward_2x4x8x4_f64 | 10.65 | 10.95 | 23 | 4224 | candle | 0.22 |
| training_forward_2x4x8x4_f64 | 7.37 | 7.61 | 17 | 1032 | candle | 0.63 |
| training_record_2x4x8x4_f64 | 8.75 | 9.11 | 20 | 6712 | candle | 0.50 |
| training_sgd_2x4x8x4_f64 | 1.83 | 1.89 | 5 | 688 | — | — |
| training_shared_backward_64x32_f64 | 22.24 | 24.34 | 8 | 49768 | candle | 1.72 |

## Сводка по каждому архиву

Учитываются ключи вида workload/kernix. Числитель в графе «Минимум» —
число сценариев, где p50 Kernix не выше наименьшего p50 альтернативы.
Знаменатель — число сценариев с альтернативами. Последний столбец проверяет
только наличие конечной положительной медианы, не численную точность.

| Архив | Все записи | Kernix | С отчётом аллокатора | Минимум | Некорректный p50 |
|---|---:|---:|---:|---:|---:|
| [0.1.1](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.1.1/raw.json) | 15 | 5 | 0 | 0/5 | 0 |
| [0.10.0-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.10.0-final/raw.json) | 108 | 31 | 31 | 9/26 | 0 |
| [0.10.0-registry-011](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.10.0-registry-011/raw.json) | 116 | 34 | 34 | 14/29 | 0 |
| [0.11.0-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.11.0-final/raw.json) | 116 | 34 | 34 | 14/29 | 0 |
| [0.11.0-registry-0111](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.11.0-registry-0111/raw.json) | 119 | 35 | 35 | 11/30 | 0 |
| [0.11.1-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.11.1-final/raw.json) | 119 | 35 | 35 | 14/30 | 0 |
| [0.11.1-registry-0120](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.11.1-registry-0120/raw.json) | 149 | 43 | 43 | 12/38 | 0 |
| [0.12.0-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.12.0-final/raw.json) | 152 | 46 | 46 | 13/41 | 0 |
| [0.12.0-git-0130](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.12.0-git-0130/raw.json) | 170 | 46 | 46 | 14/41 | 0 |
| [0.13.0-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.0-final/raw.json) | 175 | 51 | 51 | 15/46 | 0 |
| [0.13.0-registry-0131](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.0-registry-0131/raw.json) | 51 | 51 | 51 | 0/0 | 0 |
| [0.13.1-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-final/raw.json) | 175 | 51 | 51 | 14/46 | 0 |
| [0.2.0](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.2.0/raw.json) | 21 | 7 | 0 | 0/7 | 0 |
| [0.3.0](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.3.0/raw.json) | 27 | 9 | 0 | 1/9 | 0 |
| [0.4.0](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.4.0/raw.json) | 38 | 13 | 0 | 5/13 | 0 |
| [0.4.0-openblas](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.4.0-openblas/raw.json) | 38 | 13 | 0 | 4/13 | 0 |
| [0.5.0](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.5.0/raw.json) | 53 | 18 | 0 | 3/18 | 0 |
| [0.5.0-registry-041f2a1](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.5.0-registry-041f2a1/raw.json) | 40 | 9 | 9 | 1/9 | 0 |
| [0.6.0-clean-041f2a1](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.6.0-clean-041f2a1/raw.json) | 40 | 9 | 9 | 1/9 | 0 |
| [0.6.0-registry-aa7347a](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.6.0-registry-aa7347a/raw.json) | 43 | 10 | 10 | 1/10 | 0 |
| [0.7.0-clean-aa7347a](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.7.0-clean-aa7347a/raw.json) | 50 | 14 | 14 | 3/13 | 0 |
| [0.7.0-registry-4f60380](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.7.0-registry-4f60380/raw.json) | 50 | 14 | 14 | 3/13 | 0 |
| [0.7.1-clean-4f60380](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.7.1-clean-4f60380/raw.json) | 50 | 14 | 14 | 5/13 | 0 |
| [0.7.1-registry-5067333](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.7.1-registry-5067333/raw.json) | 62 | 16 | 16 | 5/15 | 0 |
| [0.7.2-clean-5067333](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.7.2-clean-5067333/raw.json) | 62 | 16 | 16 | 8/15 | 0 |
| [0.7.2-registry-bc459f4](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.7.2-registry-bc459f4/raw.json) | 80 | 19 | 19 | 8/18 | 0 |
| [0.7.3-clean-bc459f4](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.7.3-clean-bc459f4/raw.json) | 80 | 19 | 19 | 9/18 | 0 |
| [0.7.3-registry-fix080](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.7.3-registry-fix080/raw.json) | 88 | 21 | 21 | 9/20 | 0 |
| [0.8.0-clean-18b91c6](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.8.0-clean-18b91c6/raw.json) | 88 | 21 | 21 | 10/20 | 0 |
| [0.8.0-registry-090](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.8.0-registry-090/raw.json) | 88 | 21 | 21 | 9/20 | 0 |
| [0.9.0-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.9.0-final/raw.json) | 100 | 25 | 25 | 11/24 | 0 |
| [0.9.0-registry-010](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.9.0-registry-010/raw.json) | 108 | 31 | 31 | 11/26 | 0 |
| [baseline-0.1.0](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-0.1.0/raw.json) | 15 | 5 | 0 | 0/5 | 0 |
| [baseline-macos-latest-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-macos-latest-40059566395/raw.json) | 116 | 34 | 34 | 7/29 | 0 |
| [baseline-macos-latest-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-macos-latest-40161751367/raw.json) | 123 | 35 | 35 | 8/30 | 0 |
| [baseline-macos-latest-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-macos-latest-40270611933/raw.json) | 153 | 43 | 43 | 8/38 | 0 |
| [baseline-macos-latest-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-macos-latest-40289723446/raw.json) | 174 | 46 | 46 | 8/41 | 0 |
| [baseline-ubuntu-24.04-arm-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-ubuntu-24.04-arm-40059566395/raw.json) | 116 | 34 | 34 | 8/29 | 0 |
| [baseline-ubuntu-24.04-arm-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-ubuntu-24.04-arm-40161751367/raw.json) | 119 | 35 | 35 | 14/30 | 0 |
| [baseline-ubuntu-24.04-arm-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-ubuntu-24.04-arm-40270611933/raw.json) | 149 | 43 | 43 | 14/38 | 0 |
| [baseline-ubuntu-24.04-arm-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-ubuntu-24.04-arm-40289723446/raw.json) | 170 | 46 | 46 | 14/41 | 0 |
| [baseline-ubuntu-latest-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-ubuntu-latest-40059566395/raw.json) | 116 | 34 | 34 | 11/29 | 0 |
| [baseline-ubuntu-latest-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-ubuntu-latest-40161751367/raw.json) | 119 | 35 | 35 | 14/30 | 0 |
| [baseline-ubuntu-latest-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-ubuntu-latest-40270611933/raw.json) | 149 | 43 | 43 | 8/38 | 0 |
| [baseline-ubuntu-latest-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-ubuntu-latest-40289723446/raw.json) | 170 | 46 | 46 | 13/41 | 0 |
| [baseline-windows-latest-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-windows-latest-40059566395/raw.json) | 116 | 34 | 34 | 12/29 | 0 |
| [baseline-windows-latest-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-windows-latest-40161751367/raw.json) | 119 | 35 | 35 | 14/30 | 0 |
| [baseline-windows-latest-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-windows-latest-40270611933/raw.json) | 149 | 43 | 43 | 13/38 | 0 |
| [baseline-windows-latest-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/baseline-windows-latest-40289723446/raw.json) | 170 | 46 | 46 | 16/41 | 0 |
| [runner-macos-latest-39720416210](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-macos-latest-39720416210/raw.json) | 88 | 21 | 21 | 5/20 | 0 |
| [runner-macos-latest-39980084433](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-macos-latest-39980084433/raw.json) | 100 | 25 | 25 | 7/24 | 0 |
| [runner-macos-latest-40000558153](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-macos-latest-40000558153/raw.json) | 108 | 31 | 31 | 8/26 | 0 |
| [runner-macos-latest-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-macos-latest-40059566395/raw.json) | 120 | 34 | 34 | 7/29 | 0 |
| [runner-macos-latest-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-macos-latest-40161751367/raw.json) | 123 | 35 | 35 | 7/30 | 0 |
| [runner-macos-latest-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-macos-latest-40270611933/raw.json) | 156 | 46 | 46 | 7/41 | 0 |
| [runner-macos-latest-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-macos-latest-40289723446/raw.json) | 179 | 51 | 51 | 8/46 | 0 |
| [runner-ubuntu-24.04-arm-39719312815](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-24.04-arm-39719312815/raw.json) | 88 | 21 | 21 | 5/20 | 0 |
| [runner-ubuntu-24.04-arm-39980084433](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-24.04-arm-39980084433/raw.json) | 100 | 25 | 25 | 7/24 | 0 |
| [runner-ubuntu-24.04-arm-40000558153](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-24.04-arm-40000558153/raw.json) | 108 | 31 | 31 | 7/26 | 0 |
| [runner-ubuntu-24.04-arm-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-24.04-arm-40059566395/raw.json) | 116 | 34 | 34 | 12/29 | 0 |
| [runner-ubuntu-24.04-arm-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-24.04-arm-40161751367/raw.json) | 119 | 35 | 35 | 14/30 | 0 |
| [runner-ubuntu-24.04-arm-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-24.04-arm-40270611933/raw.json) | 152 | 46 | 46 | 15/41 | 0 |
| [runner-ubuntu-24.04-arm-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-24.04-arm-40289723446/raw.json) | 175 | 51 | 51 | 14/46 | 0 |
| [runner-ubuntu-latest-39719312815](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-latest-39719312815/raw.json) | 88 | 21 | 21 | 8/20 | 0 |
| [runner-ubuntu-latest-39980084433](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-latest-39980084433/raw.json) | 100 | 25 | 25 | 13/24 | 0 |
| [runner-ubuntu-latest-40000558153](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-latest-40000558153/raw.json) | 108 | 31 | 31 | 10/26 | 0 |
| [runner-ubuntu-latest-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-latest-40059566395/raw.json) | 116 | 34 | 34 | 13/29 | 0 |
| [runner-ubuntu-latest-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-latest-40161751367/raw.json) | 119 | 35 | 35 | 13/30 | 0 |
| [runner-ubuntu-latest-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-latest-40270611933/raw.json) | 152 | 46 | 46 | 8/41 | 0 |
| [runner-ubuntu-latest-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-ubuntu-latest-40289723446/raw.json) | 175 | 51 | 51 | 14/46 | 0 |
| [runner-windows-latest-39719312815](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-windows-latest-39719312815/raw.json) | 88 | 21 | 21 | 8/20 | 0 |
| [runner-windows-latest-39980084433](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-windows-latest-39980084433/raw.json) | 100 | 25 | 25 | 5/24 | 0 |
| [runner-windows-latest-40000558153](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-windows-latest-40000558153/raw.json) | 108 | 31 | 31 | 8/26 | 0 |
| [runner-windows-latest-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-windows-latest-40059566395/raw.json) | 116 | 34 | 34 | 11/29 | 0 |
| [runner-windows-latest-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-windows-latest-40161751367/raw.json) | 119 | 35 | 35 | 13/30 | 0 |
| [runner-windows-latest-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-windows-latest-40270611933/raw.json) | 152 | 46 | 46 | 14/41 | 0 |
| [runner-windows-latest-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/runner-windows-latest-40289723446/raw.json) | 175 | 51 | 51 | 16/46 | 0 |

## Парные исторические сравнения

В 24 архивах paired.json проверено 419 отношений и интервалов. Столбцы
«Быстрее» и «Медленнее» считают только случаи, когда опубликованный 95%-й
интервал целиком ниже или выше 1. Это исследовательские сравнения без
поправки на множество гипотез. Например, в [0.13.1 против 0.13.0](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-paired-final/README.md)
медиана для CSR×CSR снизилась на 28%, для QR 256×64 выросла на 2,2%,
для GEMM 128 f32 выросла на 0,9%.

| Сравнение | Сценариев | Быстрее | Медленнее |
|---|---:|---:|---:|
| [0.10.0-paired-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.10.0-paired-final/paired.json) | 13 | 5 | 0 |
| [0.11.0-paired-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.11.0-paired-final/paired.json) | 12 | 2 | 1 |
| [0.11.1-paired-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.11.1-paired-final/paired.json) | 16 | 4 | 0 |
| [0.12.0-paired-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.12.0-paired-final/paired.json) | 24 | 9 | 2 |
| [0.13.0-paired-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.0-paired-final/paired.json) | 24 | 0 | 1 |
| [0.13.1-paired-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.13.1-paired-final/paired.json) | 12 | 6 | 2 |
| [0.8.0-paired-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.8.0-paired-final/paired.json) | 7 | 4 | 2 |
| [0.9.0-paired-final](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/0.9.0-paired-final/paired.json) | 7 | 0 | 0 |
| [paired-macos-latest-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-macos-latest-40059566395/paired.json) | 12 | 5 | 0 |
| [paired-macos-latest-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-macos-latest-40161751367/paired.json) | 16 | 1 | 0 |
| [paired-macos-latest-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-macos-latest-40270611933/paired.json) | 24 | 5 | 0 |
| [paired-macos-latest-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-macos-latest-40289723446/paired.json) | 24 | 1 | 1 |
| [paired-ubuntu-24.04-arm-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-ubuntu-24.04-arm-40059566395/paired.json) | 12 | 11 | 1 |
| [paired-ubuntu-24.04-arm-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-ubuntu-24.04-arm-40161751367/paired.json) | 16 | 2 | 1 |
| [paired-ubuntu-24.04-arm-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-ubuntu-24.04-arm-40270611933/paired.json) | 24 | 6 | 5 |
| [paired-ubuntu-24.04-arm-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-ubuntu-24.04-arm-40289723446/paired.json) | 24 | 1 | 3 |
| [paired-ubuntu-latest-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-ubuntu-latest-40059566395/paired.json) | 12 | 2 | 2 |
| [paired-ubuntu-latest-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-ubuntu-latest-40161751367/paired.json) | 16 | 3 | 5 |
| [paired-ubuntu-latest-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-ubuntu-latest-40270611933/paired.json) | 24 | 5 | 1 |
| [paired-ubuntu-latest-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-ubuntu-latest-40289723446/paired.json) | 24 | 3 | 2 |
| [paired-windows-latest-40059566395](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-windows-latest-40059566395/paired.json) | 12 | 2 | 0 |
| [paired-windows-latest-40161751367](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-windows-latest-40161751367/paired.json) | 16 | 3 | 0 |
| [paired-windows-latest-40270611933](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-windows-latest-40270611933/paired.json) | 24 | 7 | 1 |
| [paired-windows-latest-40289723446](https://github.com/moderubias/kernix/blob/v0.14.0/benchmarks/results/paired-windows-latest-40289723446/paired.json) | 24 | 3 | 1 |
