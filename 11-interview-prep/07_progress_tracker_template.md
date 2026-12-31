# Progress tracker — see what you know, and what comes next

**11 · Interview preparation · Lesson 07** · ~20 min · Level: Core · Prerequisites: none · updated: 2026-12-31

<!-- waive: code — this page is a checklist, there is nothing to run -->
<!-- waive: links — every link on this page leads to a lesson of the course -->

## What you'll learn

- Make a private copy of this page that is never uploaded.
- Mark each lesson with an honest number instead of a simple tick.
- Use a mistakes log and a short weekly review, so that you repeat the right things.

## Big picture

A pilot doesn't trust the feeling "everything is fine" before the start. There is a checklist, and each item is touched. Learning needs the same. After three weeks, a lesson feels familiar because you *recognise* it. In an interview, you have to *produce* it, aloud and without the page in front of you.

So this tracker doesn't ask "did you read it?". It asks "what can you still do without looking?".

```mermaid
flowchart LR
    A["Read a lesson,<br/>solve its exercises"] --> B["Give it a number,<br/>0 to 3"]
    B --> C["Write mistakes<br/>into the log"]
    C --> D["Weekly review:<br/>repeat the 1s"]
    D --> B
```

**Reading the diagram:** the number isn't final. It goes up when you can explain the topic a week later, and down when you can't.

## 1. Make your private copy

The names of files with `.private.` in them are ignored by git in this repository, so your notes stay on your computer. Copy this page **inside the same folder**; then all links keep working:

```bash
cd 11-interview-prep
cp 07_progress_tracker_template.md PROGRESS.private.md
git check-ignore PROGRESS.private.md       # prints the file name: git ignores it
```

Work only in the copy. In the VS Code preview (`Ctrl+Shift+V`) you see the lists as boxes. You tick a box by writing `[x]` instead of `[ ]`.

## 2. One number per lesson

Every line below starts with a `0`. Change it when you have worked through the lesson:

| Number | Meaning | Test |
|---|---|---|
| `0` | not started | – |
| `1` | I recognise it | I understand the text when I read it |
| `2` | I can do it | I solved the exercises, and I can explain the topic in two minutes without looking |
| `3` | I can defend it | I answer the "and what if …?" questions, a week later |

**Tick the box at `2`.** For interviews, a broad base of 2s with a few 3s in your favourite topics is better than a handful of 3s with holes in between. An honest `1` is useful, because it tells you what to do on Sunday. A flattering `2` only surprises you later.

## 3. The mistakes log

This is the most valuable part, and the one that people skip. Write one line whenever an exercise, a LeetCode problem or a mock answer went wrong. Write down the *cause*, not the topic.

| Date | Lesson or problem | What went wrong | What I do differently | Repeat on | Done |
|---|---|---|---|---|---|
| *3 Feb* | *Sliding window, LC 3* | *moved the left edge by one step instead of jumping* | *say aloud what the window guarantees* | *10 Feb* | |
| | | | | | |

The first line is an example. Good dates for the repetition are the next day, a week later and a month later.

## 4. The weekly review (20 minutes)

| Week | Hours | New 2s | What fell back to 1 | Biggest gap | Next week's three goals |
|---|---|---|---|---|---|
| 1 | | | | | |
| 2 | | | | | |
| 3 | | | | | |
| 4 | | | | | |

Three questions are enough:

1. Which `1` would hurt most in my next interview? That lesson comes first.
2. Which line of the mistakes log is due this week?
3. Did I speak at least three answers aloud?

## 5. Mock interviews and applications

| Date | Kind | With whom | Score | What to repeat |
|---|---|---|---|---|
| | coding, SQL, statistics, ML, system design, behavioural | | | |

| Company | Role | Applied | Stage | Next step, with date | What they asked about |
|---|---|---|---|---|---|
| | | | | | |

Write the last column on the same day. After two days you have forgotten half of it. Keep the content of a confidential test to yourself, and note only the topic.

## 6. Overview

The hours are the sum of the times at the top of the lessons. LeetCode problems, projects and mock interviews come on top. Nobody needs everything on this list before the first interview: choose your path in the [root README](../README.md#study-paths).

| Track | Entries | Core lessons | All | My 2s and 3s |
|---|---|---|---|---|
| [01 · Python — from zero to advanced](#01--python--from-zero-to-advanced) | 49 | 65 h | 68 h | 0 |
| [02.1 · Databases — SQL, NoSQL and design](#021--databases--sql-nosql-and-design) | 27 | 47 h | 47 h | 0 |
| [02.2 · Operating systems](#022--operating-systems) | 10 | 20 h | 20 h | 0 |
| [02.3 · Networking](#023--networking) | 10 | 18 h | 18 h | 0 |
| [02.4 · Software engineering and project management](#024--software-engineering-and-project-management) | 10 | 16 h | 16 h | 0 |
| [03 · Math for data science](#03--math-for-data-science) | 29 | 40 h | 41 h | 0 |
| [04 · Data science](#04--data-science) | 16 | 22 h | 23 h | 0 |
| [05 · Machine learning](#05--machine-learning) | 29 | 41 h | 43 h | 0 |
| [06 · Deep learning](#06--deep-learning) | 19 | 27 h | 28 h | 0 |
| [07 · Generative AI](#07--generative-ai) | 64 | 80 h | 88 h | 0 |
| [08 · Data structures and algorithms](#08--data-structures-and-algorithms) | 25 | 38 h | 40 h | 0 |
| [09 · Rust — from scratch, for Python developers](#09--rust--from-scratch-for-python-developers) | 46 | 55 h | 61 h | 0 |
| [10 · System design](#10--system-design) | 33 | 48 h | 52 h | 0 |
| [12 · Cybersecurity](#12--cybersecurity) | 34 | 45 h | 50 h | 0 |
| [13 · Go — from scratch, for people who know some Python and Rust](#13--go--from-scratch-for-people-who-know-some-python-and-rust) | 41 | 50 h | 56 h | 0 |
| **All** | **442** | **612 h** | **650 h** | |

## 7. The checklists

### 01 · Python — from zero to advanced

**01-basics** · 17 h

- [ ] `0` 01 [Getting started](../01-python/01-basics/01_getting_started.ipynb) · 45 min
- [ ] `0` 02 [Variables and types](../01-python/01-basics/02_variables_and_types.ipynb) · 60 min
- [ ] `0` 03 [Numbers and operators](../01-python/01-basics/03_numbers_and_operators.ipynb) · 70 min
- [ ] `0` 04 [Strings](../01-python/01-basics/04_strings.ipynb) · 80 min
- [ ] `0` 05 [Conditionals](../01-python/01-basics/05_conditionals.ipynb) · 70 min
- [ ] `0` 06 [Loops](../01-python/01-basics/06_loops.ipynb) · 75 min
- [ ] `0` 07 [Lists](../01-python/01-basics/07_lists.ipynb) · 85 min
- [ ] `0` 08 [Tuples and unpacking](../01-python/01-basics/08_tuples_and_unpacking.ipynb) · 60 min
- [ ] `0` 09 [Dictionaries](../01-python/01-basics/09_dictionaries.ipynb) · 80 min
- [ ] `0` 10 [Sets](../01-python/01-basics/10_sets.ipynb) · 60 min
- [ ] `0` 11 [Functions](../01-python/01-basics/11_functions.ipynb) · 90 min
- [ ] `0` 12 [Files and I/O](../01-python/01-basics/12_files_and_io.ipynb) · 80 min
- [ ] `0` 13 [Errors and exceptions](../01-python/01-basics/13_errors_and_exceptions.ipynb) · 75 min
- [ ] `0` 14 [Modules packages and envs](../01-python/01-basics/14_modules_packages_and_envs.ipynb) · 75 min

**02-intermediate** · 15 h

- [ ] `0` 01 [References mutability copying](../01-python/02-intermediate/01_references_mutability_copying.ipynb) · 75 min
- [ ] `0` 02 [Comprehensions and functional tools](../01-python/02-intermediate/02_comprehensions_and_functional_tools.ipynb) · 80 min
- [ ] `0` 03 [Scope and closures](../01-python/02-intermediate/03_scope_and_closures.ipynb) · 75 min
- [ ] `0` 04 [OOP classes and objects](../01-python/02-intermediate/04_oop_classes_and_objects.ipynb) · 90 min
- [ ] `0` 05 [OOP inheritance and composition](../01-python/02-intermediate/05_oop_inheritance_and_composition.ipynb) · 90 min
- [ ] `0` 06 [Python data model](../01-python/02-intermediate/06_python_data_model.ipynb) · 90 min
- [ ] `0` 07 [Dataclasses enums namedtuples](../01-python/02-intermediate/07_dataclasses_enums_namedtuples.ipynb) · 75 min
- [ ] `0` 08 [Iterators and iteration protocol](../01-python/02-intermediate/08_iterators_and_iteration_protocol.ipynb) · 75 min
- [ ] `0` 09 [Strings text and regex](../01-python/02-intermediate/09_strings_text_and_regex.ipynb) · 90 min
- [ ] `0` 10 [Dates times and stdlib tour](../01-python/02-intermediate/10_dates_times_and_stdlib_tour.ipynb) · 90 min
- [ ] `0` 11 [Testing and debugging](../01-python/02-intermediate/11_testing_and_debugging.ipynb) · 90 min

**03-advanced** · 16 h

- [ ] `0` 01 [Generators](../01-python/03-advanced/01_generators.ipynb) · 90 min
- [ ] `0` 02 [Decorators](../01-python/03-advanced/02_decorators.ipynb) · 90 min
- [ ] `0` 03 [Context managers](../01-python/03-advanced/03_context_managers.ipynb) · 90 min
- [ ] `0` 04 [Functools and itertools](../01-python/03-advanced/04_functools_and_itertools.ipynb) · 100 min
- [ ] `0` 05 [Descriptors and attribute access](../01-python/03-advanced/05_descriptors_and_attribute_access.ipynb) · Stretch · 60 min
- [ ] `0` 06 [Metaclasses and class creation](../01-python/03-advanced/06_metaclasses_and_class_creation.ipynb) · Stretch · 60 min
- [ ] `0` 07 [Memory and performance](../01-python/03-advanced/07_memory_and_performance.ipynb) · 90 min
- [ ] `0` 08 [Concurrency threads processes GIL](../01-python/03-advanced/08_concurrency_threads_processes_gil.ipynb) · 100 min
- [ ] `0` 09 [Asyncio](../01-python/03-advanced/09_asyncio.ipynb) · 100 min
- [ ] `0` 10 [Packaging and tooling](../01-python/03-advanced/10_packaging_and_tooling.ipynb) · 90 min
- [ ] `0` 11 [Pythonic idioms and gotchas](../01-python/03-advanced/11_pythonic_idioms_and_gotchas.ipynb) · 80 min

**04-data-structures** · 13 h

- [ ] `0` 01 [Big O for Python built-ins](../01-python/04-data-structures/01_big_o_for_python_builtins.ipynb) · 90 min
- [ ] `0` 02 [List internals](../01-python/04-data-structures/02_list_internals.ipynb) · 80 min
- [ ] `0` 03 [Dict and set internals](../01-python/04-data-structures/03_dict_and_set_internals.ipynb) · 90 min
- [ ] `0` 04 [Collections module](../01-python/04-data-structures/04_collections_module.ipynb) · 85 min
- [ ] `0` 05 [Heapq and priority queues](../01-python/04-data-structures/05_heapq_and_priority_queues.ipynb) · 90 min
- [ ] `0` 06 [Bisect and sorted lists](../01-python/04-data-structures/06_bisect_and_sorted_lists.ipynb) · 75 min
- [ ] `0` 07 [Sortedcontainers](../01-python/04-data-structures/07_sortedcontainers.ipynb) · 80 min
- [ ] `0` 08 [Stacks queues and thread safe queues](../01-python/04-data-structures/08_stacks_queues_and_thread_safe_queues.ipynb) · 80 min
- [ ] `0` 09 [Arrays bytes and memoryview](../01-python/04-data-structures/09_arrays_bytes_and_memoryview.ipynb) · Stretch · 50 min
- [ ] `0` 10 [Choosing the right structure](../01-python/04-data-structures/10_choosing_the_right_structure.ipynb) · 75 min

**05-projects** · 6 h

- [ ] `0` 01 [CLI todo app](../01-python/05-projects/01_cli_todo_app.ipynb) · 120 min
- [ ] `0` 02 [Text analyzer](../01-python/05-projects/02_text_analyzer.ipynb) · 120 min
- [ ] `0` 03 [Inventory or bank system](../01-python/05-projects/03_inventory_or_bank_system.ipynb) · 150 min

- [ ] `0` [Interview bank](../01-python/interview.md): all questions answered aloud

### 02.1 · Databases — SQL, NoSQL and design

**Lessons** · 34 h

- [ ] `0` 01 [What is a database](../02-core-cs/01-databases/01_what_is_a_database.md) · 60 min
- [ ] `0` 02 [Relational model and keys](../02-core-cs/01-databases/02_relational_model_and_keys.ipynb) · 90 min
- [ ] `0` 03 [SQL basics select](../02-core-cs/01-databases/03_sql_basics_select.ipynb) · 90 min
- [ ] `0` 04 [Aggregation and grouping](../02-core-cs/01-databases/04_aggregation_and_grouping.ipynb) · 90 min
- [ ] `0` 05 [Joins](../02-core-cs/01-databases/05_joins.ipynb) · 90 min
- [ ] `0` 06 [Subqueries and CTEs](../02-core-cs/01-databases/06_subqueries_and_ctes.ipynb) · 90 min
- [ ] `0` 07 [Window functions](../02-core-cs/01-databases/07_window_functions.ipynb) · 100 min
- [ ] `0` 08 [Modifying data and DDL](../02-core-cs/01-databases/08_modifying_data_and_ddl.ipynb) · 90 min
- [ ] `0` 09 [Normalization](../02-core-cs/01-databases/09_normalization.md) + [lab](../02-core-cs/01-databases/09_normalization_lab.ipynb) · 150 min
- [ ] `0` 10 [Indexes and query performance](../02-core-cs/01-databases/10_indexes_and_query_performance.ipynb) · 100 min
- [ ] `0` 11 [Transactions and concurrency](../02-core-cs/01-databases/11_transactions_and_concurrency.md) + [lab](../02-core-cs/01-databases/11_transactions_and_concurrency_lab.ipynb) · 175 min
- [ ] `0` 12 [Database design case study](../02-core-cs/01-databases/12_database_design_case_study.md) + [lab](../02-core-cs/01-databases/12_database_design_case_study_lab.ipynb) · 175 min
- [ ] `0` 13 [NoSQL fundamentals](../02-core-cs/01-databases/13_nosql_fundamentals.md) + [lab](../02-core-cs/01-databases/13_nosql_fundamentals_lab.ipynb) · 165 min
- [ ] `0` 14 [NoSQL data modeling](../02-core-cs/01-databases/14_nosql_data_modeling.md) + [lab](../02-core-cs/01-databases/14_nosql_data_modeling_lab.ipynb) · 180 min
- [ ] `0` 15 [Replication sharding and scaling](../02-core-cs/01-databases/15_replication_sharding_and_scaling.md) + [lab](../02-core-cs/01-databases/15_replication_sharding_and_scaling_lab.ipynb) · 180 min
- [ ] `0` 16 [SQL for analytics patterns](../02-core-cs/01-databases/16_sql_for_analytics_patterns.ipynb) · 100 min
- [ ] `0` 17 [SQL interview playbook](../02-core-cs/01-databases/17_sql_interview_playbook.ipynb) · 100 min

**assignments** · 13 h

- [ ] `0` A1 [Select filter sort](../02-core-cs/01-databases/assignments/A1_select_filter_sort.ipynb) · 60 min
- [ ] `0` A2 [Aggregation](../02-core-cs/01-databases/assignments/A2_aggregation.ipynb) · 60 min
- [ ] `0` A3 [Joins](../02-core-cs/01-databases/assignments/A3_joins.ipynb) · 60 min
- [ ] `0` A4 [Subqueries CTEs](../02-core-cs/01-databases/assignments/A4_subqueries_ctes.ipynb) · 75 min
- [ ] `0` A5 [Window functions](../02-core-cs/01-databases/assignments/A5_window_functions.ipynb) · 75 min
- [ ] `0` A6 [DDL constraints upsert](../02-core-cs/01-databases/assignments/A6_ddl_constraints_upsert.ipynb) · 75 min
- [ ] `0` A7 [Design and normalization](../02-core-cs/01-databases/assignments/A7_design_and_normalization.ipynb) · 90 min
- [ ] `0` A8 [Indexes and transactions scenarios](../02-core-cs/01-databases/assignments/A8_indexes_and_transactions_scenarios.ipynb) · 90 min
- [ ] `0` A9 [Analytics capstone](../02-core-cs/01-databases/assignments/A9_analytics_capstone.ipynb) · 120 min
- [ ] `0` A10 [NoSQL modeling](../02-core-cs/01-databases/assignments/A10_nosql_modeling.ipynb) · 100 min

- [ ] `0` [Interview bank](../02-core-cs/01-databases/interview.md): all questions answered aloud

### 02.2 · Operating systems

- [ ] `0` 01 [What an OS does](../02-core-cs/02-operating-systems/01_what_an_os_does.md) · 75 min
- [ ] `0` 02 [Processes](../02-core-cs/02-operating-systems/02_processes.md) · 90 min
- [ ] `0` 03 [Threads and concurrency basics](../02-core-cs/02-operating-systems/03_threads_and_concurrency_basics.md) · 80 min
- [ ] `0` 04 [CPU scheduling](../02-core-cs/02-operating-systems/04_cpu_scheduling.md) + [lab](../02-core-cs/02-operating-systems/04_cpu_scheduling_lab.ipynb) · 175 min
- [ ] `0` 05 [Synchronization](../02-core-cs/02-operating-systems/05_synchronization.md) + [lab](../02-core-cs/02-operating-systems/05_synchronization_lab.ipynb) · 185 min
- [ ] `0` 06 [Deadlocks](../02-core-cs/02-operating-systems/06_deadlocks.md) · 100 min
- [ ] `0` 07 [Memory management](../02-core-cs/02-operating-systems/07_memory_management.md) · 110 min
- [ ] `0` 08 [Virtual memory](../02-core-cs/02-operating-systems/08_virtual_memory.md) + [lab](../02-core-cs/02-operating-systems/08_virtual_memory_lab.ipynb) · 185 min
- [ ] `0` 09 [Storage file systems and I/O](../02-core-cs/02-operating-systems/09_storage_file_systems_and_io.md) · 110 min
- [ ] `0` 10 [OS for data and ML engineers](../02-core-cs/02-operating-systems/10_os_for_data_and_ml_engineers.md) · 110 min

- [ ] `0` [Interview bank](../02-core-cs/02-operating-systems/interview.md): all questions answered aloud

### 02.3 · Networking

- [ ] `0` 01 [Networking fundamentals](../02-core-cs/03-networking/01_networking_fundamentals.md) · 75 min
- [ ] `0` 02 [IP addressing and routing](../02-core-cs/03-networking/02_ip_addressing_and_routing.md) + [lab](../02-core-cs/03-networking/02_ip_addressing_and_routing_lab.ipynb) · 160 min
- [ ] `0` 03 [TCP and UDP](../02-core-cs/03-networking/03_tcp_and_udp.md) + [lab](../02-core-cs/03-networking/03_tcp_and_udp_lab.ipynb) · 170 min
- [ ] `0` 04 [DNS](../02-core-cs/03-networking/04_dns.md) · 80 min
- [ ] `0` 05 [HTTP](../02-core-cs/03-networking/05_http.md) · 100 min
- [ ] `0` 06 [TLS and HTTPS](../02-core-cs/03-networking/06_tls_and_https.md) · 100 min
- [ ] `0` 07 [APIs REST gRPC GraphQL WebSockets](../02-core-cs/03-networking/07_apis_rest_grpc_graphql_websockets.md) · 100 min
- [ ] `0` 08 [Socket programming lab](../02-core-cs/03-networking/08_socket_programming_lab.ipynb) · 90 min
- [ ] `0` 09 [What happens when you type a URL](../02-core-cs/03-networking/09_what_happens_when_you_type_a_url.md) · 90 min
- [ ] `0` 10 [Networking in the cloud](../02-core-cs/03-networking/10_networking_in_the_cloud.md) · 100 min

- [ ] `0` [Interview bank](../02-core-cs/03-networking/interview.md): all questions answered aloud

### 02.4 · Software engineering and project management

- [ ] `0` 01 [SDLC models](../02-core-cs/04-software-engineering/01_sdlc_models.md) · 60 min
- [ ] `0` 02 [Agile and Scrum](../02-core-cs/04-software-engineering/02_agile_and_scrum.md) + [lab](../02-core-cs/04-software-engineering/02_agile_and_scrum_lab.ipynb) · 120 min
- [ ] `0` 03 [Kanban and lean](../02-core-cs/04-software-engineering/03_kanban_and_lean.md) + [lab](../02-core-cs/04-software-engineering/03_kanban_and_lean_lab.ipynb) · 120 min
- [ ] `0` 04 [Requirements and estimation](../02-core-cs/04-software-engineering/04_requirements_and_estimation.md) · 75 min
- [ ] `0` 05 [Project management essentials](../02-core-cs/04-software-engineering/05_project_management_essentials.md) + [lab](../02-core-cs/04-software-engineering/05_project_management_essentials_lab.ipynb) · 130 min
- [ ] `0` 06 [Data science project lifecycle](../02-core-cs/04-software-engineering/06_data_science_project_lifecycle.md) · 75 min
- [ ] `0` 07 [Git and collaboration](../02-core-cs/04-software-engineering/07_git_and_collaboration.md) · 90 min
- [ ] `0` 08 [Testing and quality](../02-core-cs/04-software-engineering/08_testing_and_quality.md) · 90 min
- [ ] `0` 09 [CI CD and DevOps](../02-core-cs/04-software-engineering/09_ci_cd_and_devops.md) · 80 min
- [ ] `0` 10 [Clean code and design principles](../02-core-cs/04-software-engineering/10_clean_code_and_design_principles.md) · 90 min

- [ ] `0` [Interview bank](../02-core-cs/04-software-engineering/interview.md): all questions answered aloud

### 03 · Math for data science

**01-foundations** · 6 h

- [ ] `0` 01 [Functions and notation](../03-math/01-foundations/01_functions_and_notation.ipynb) · 75 min
- [ ] `0` 02 [Derivatives refresher](../03-math/01-foundations/02_derivatives_refresher.ipynb) · 75 min
- [ ] `0` 03 [Partial derivatives and gradients](../03-math/01-foundations/03_partial_derivatives_and_gradients.ipynb) · 75 min
- [ ] `0` 04 [Gradient descent](../03-math/01-foundations/04_gradient_descent.ipynb) · 75 min
- [ ] `0` 05 [Integrals and area](../03-math/01-foundations/05_integrals_and_area.ipynb) · 75 min

**02-linear-algebra** · 10 h

- [ ] `0` 01 [Vectors](../03-math/02-linear-algebra/01_vectors.ipynb) · 75 min
- [ ] `0` 02 [Matrices and operations](../03-math/02-linear-algebra/02_matrices_and_operations.ipynb) · 80 min
- [ ] `0` 03 [Linear transformations and determinants](../03-math/02-linear-algebra/03_linear_transformations_and_determinants.ipynb) · 80 min
- [ ] `0` 04 [Linear systems and least squares](../03-math/02-linear-algebra/04_linear_systems_and_least_squares.ipynb) · 85 min
- [ ] `0` 05 [Eigenvalues and eigenvectors](../03-math/02-linear-algebra/05_eigenvalues_and_eigenvectors.ipynb) · 85 min
- [ ] `0` 06 [SVD and PCA](../03-math/02-linear-algebra/06_svd_and_pca.ipynb) · 90 min
- [ ] `0` 07 [Matrix calculus for ML](../03-math/02-linear-algebra/07_matrix_calculus_for_ml.ipynb) · 90 min

**03-probability** · 10 h

- [ ] `0` 01 [Probability basics and counting](../03-math/03-probability/01_probability_basics_and_counting.ipynb) · 75 min
- [ ] `0` 02 [Conditional probability and Bayes](../03-math/03-probability/02_conditional_probability_and_bayes.ipynb) · 80 min
- [ ] `0` 03 [Random variables](../03-math/03-probability/03_random_variables.ipynb) · 80 min
- [ ] `0` 04 [Common distributions](../03-math/03-probability/04_common_distributions.ipynb) · 85 min
- [ ] `0` 05 [Joint distributions covariance correlation](../03-math/03-probability/05_joint_distributions_covariance_correlation.ipynb) · 85 min
- [ ] `0` 06 [LLN and CLT](../03-math/03-probability/06_lln_and_clt.ipynb) · 80 min
- [ ] `0` 07 [MLE and MAP](../03-math/03-probability/07_mle_and_map.ipynb) · 85 min

**04-statistics** · 13 h

- [ ] `0` 01 [Descriptive statistics](../03-math/04-statistics/01_descriptive_statistics.ipynb) · 80 min
- [ ] `0` 02 [Sampling and estimation](../03-math/04-statistics/02_sampling_and_estimation.ipynb) · 85 min
- [ ] `0` 03 [Confidence intervals](../03-math/04-statistics/03_confidence_intervals.ipynb) · 90 min
- [ ] `0` 04 [Hypothesis testing](../03-math/04-statistics/04_hypothesis_testing.ipynb) · 95 min
- [ ] `0` 05 [Common statistical tests](../03-math/04-statistics/05_common_statistical_tests.ipynb) · 100 min
- [ ] `0` 06 [A/B testing](../03-math/04-statistics/06_ab_testing.ipynb) · 120 min
- [ ] `0` 07 [Regression and correlation statistics](../03-math/04-statistics/07_regression_and_correlation_statistics.ipynb) · 110 min
- [ ] `0` 08 [Bayesian thinking](../03-math/04-statistics/08_bayesian_thinking.ipynb) · 100 min

**05-information-and-numerics** · 2 h

- [ ] `0` 01 [Entropy, cross-entropy and KL divergence](../03-math/05-information-and-numerics/01_entropy_cross_entropy_kl.ipynb) · 80 min
- [ ] `0` 02 [Numerical computing essentials](../03-math/05-information-and-numerics/02_numerical_computing_essentials.ipynb) · Stretch · 60 min

- [ ] `0` [Interview bank](../03-math/interview.md): all questions answered aloud

### 04 · Data science

- [ ] `0` 01 [Data science workflow](../04-data-science/01_data_science_workflow.ipynb) · 70 min
- [ ] `0` 02 [NumPy essentials](../04-data-science/02_numpy_essentials.ipynb) · 80 min
- [ ] `0` 03 [Pandas basics](../04-data-science/03_pandas_basics.ipynb) · 85 min
- [ ] `0` 04 [Pandas groupby and aggregation](../04-data-science/04_pandas_groupby_and_aggregation.ipynb) · 85 min
- [ ] `0` 05 [Pandas combining and reshaping](../04-data-science/05_pandas_combining_and_reshaping.ipynb) · 85 min
- [ ] `0` 06 [Pandas time series](../04-data-science/06_pandas_time_series.ipynb) · 85 min
- [ ] `0` 07 [Data collection](../04-data-science/07_data_collection.ipynb) · 85 min
- [ ] `0` 08 [Data cleaning](../04-data-science/08_data_cleaning.ipynb) · 90 min
- [ ] `0` 09 [EDA univariate and bivariate](../04-data-science/09_eda_univariate_and_bivariate.ipynb) · 90 min
- [ ] `0` 10 [EDA case study](../04-data-science/10_eda_case_study.ipynb) · 90 min
- [ ] `0` 11 [Data visualization principles](../04-data-science/11_data_visualization_principles.ipynb) · 90 min
- [ ] `0` 12 [Feature engineering basics](../04-data-science/12_feature_engineering_basics.ipynb) · 90 min
- [ ] `0` 13 [Feature engineering advanced and selection](../04-data-science/13_feature_engineering_advanced_and_selection.ipynb) · 90 min
- [ ] `0` 14 [Data leakage and splitting](../04-data-science/14_data_leakage_and_splitting.ipynb) · 90 min
- [ ] `0` 15 [Working with larger data](../04-data-science/15_working_with_larger_data.ipynb) · Stretch · 60 min
- [ ] `0` 16 [DS case study end to end](../04-data-science/16_ds_case_study_end_to_end.ipynb) · 90 min

- [ ] `0` [Interview bank](../04-data-science/interview.md): all questions answered aloud

### 05 · Machine learning

**01-foundations** · 5 h

- [ ] `0` 01 [What is machine learning](../05-machine-learning/01-foundations/01_what_is_machine_learning.ipynb) · 75 min
- [ ] `0` 02 [ML workflow and generalization](../05-machine-learning/01-foundations/02_ml_workflow_and_generalization.ipynb) · 80 min
- [ ] `0` 03 [Bias variance tradeoff](../05-machine-learning/01-foundations/03_bias_variance_tradeoff.ipynb) · 80 min
- [ ] `0` 04 [KNN from scratch](../05-machine-learning/01-foundations/04_knn_from_scratch.ipynb) · 85 min

**02-supervised** · 12 h

- [ ] `0` 01 [Linear regression](../05-machine-learning/02-supervised/01_linear_regression.ipynb) · 85 min
- [ ] `0` 02 [Regularization](../05-machine-learning/02-supervised/02_regularization.ipynb) · 85 min
- [ ] `0` 03 [Logistic regression](../05-machine-learning/02-supervised/03_logistic_regression.ipynb) · 90 min
- [ ] `0` 04 [Decision trees](../05-machine-learning/02-supervised/04_decision_trees.ipynb) · 90 min
- [ ] `0` 05 [Ensembles bagging random forests](../05-machine-learning/02-supervised/05_ensembles_bagging_random_forests.ipynb) · 90 min
- [ ] `0` 06 [Gradient boosting](../05-machine-learning/02-supervised/06_gradient_boosting.ipynb) · 100 min
- [ ] `0` 07 [Support vector machines](../05-machine-learning/02-supervised/07_support_vector_machines.ipynb) · 90 min
- [ ] `0` 08 [Naive Bayes and probabilistic classifiers](../05-machine-learning/02-supervised/08_naive_bayes_and_probabilistic_classifiers.ipynb) · Stretch · 60 min

**03-unsupervised** · 7 h

- [ ] `0` 01 [K-means clustering](../05-machine-learning/03-unsupervised/01_kmeans_clustering.ipynb) · 85 min
- [ ] `0` 02 [Hierarchical and density clustering](../05-machine-learning/03-unsupervised/02_hierarchical_and_density_clustering.ipynb) · 85 min
- [ ] `0` 03 [Gaussian mixture models](../05-machine-learning/03-unsupervised/03_gaussian_mixture_models.ipynb) · Stretch · 70 min
- [ ] `0` 04 [Dimensionality reduction](../05-machine-learning/03-unsupervised/04_dimensionality_reduction.ipynb) · 85 min
- [ ] `0` 05 [Anomaly detection](../05-machine-learning/03-unsupervised/05_anomaly_detection.ipynb) · 90 min

**04-evaluation-and-tuning** · 9 h

- [ ] `0` 01 [Regression metrics](../05-machine-learning/04-evaluation-and-tuning/01_regression_metrics.ipynb) · 75 min
- [ ] `0` 02 [Classification metrics](../05-machine-learning/04-evaluation-and-tuning/02_classification_metrics.ipynb) · 90 min
- [ ] `0` 03 [Cross validation](../05-machine-learning/04-evaluation-and-tuning/03_cross_validation.ipynb) · 90 min
- [ ] `0` 04 [Hyperparameter tuning](../05-machine-learning/04-evaluation-and-tuning/04_hyperparameter_tuning.ipynb) · 90 min
- [ ] `0` 05 [Imbalanced data](../05-machine-learning/04-evaluation-and-tuning/05_imbalanced_data.ipynb) · 90 min
- [ ] `0` 06 [Model interpretability](../05-machine-learning/04-evaluation-and-tuning/06_model_interpretability.ipynb) · 90 min

**05-practice** · 11 h

- [ ] `0` 01 [Pipelines and column transformers](../05-machine-learning/05-practice/01_pipelines_and_column_transformers.ipynb) · 90 min
- [ ] `0` 02 [Time series forecasting](../05-machine-learning/05-practice/02_time_series_forecasting.ipynb) · 110 min
- [ ] `0` 03 [Recommender systems basics](../05-machine-learning/05-practice/03_recommender_systems_basics.ipynb) · 110 min
- [ ] `0` 04 [MLOps essentials](../05-machine-learning/05-practice/04_mlops_essentials.ipynb) · 110 min
- [ ] `0` 05 [ML system design](../05-machine-learning/05-practice/05_ml_system_design.ipynb) · 110 min
- [ ] `0` 06 [ML project end to end](../05-machine-learning/05-practice/06_ml_project_end_to_end.ipynb) · 120 min

- [ ] `0` [Interview bank](../05-machine-learning/interview.md): all questions answered aloud

### 06 · Deep learning

- [ ] `0` 01 [Neurons and perceptrons](../06-deep-learning/01_neurons_and_perceptrons.ipynb) · 75 min
- [ ] `0` 02 [Activation functions](../06-deep-learning/02_activation_functions.ipynb) · 75 min
- [ ] `0` 03 [Loss functions](../06-deep-learning/03_loss_functions.ipynb) · 75 min
- [ ] `0` 04 [Backpropagation from scratch](../06-deep-learning/04_backpropagation_from_scratch.ipynb) · 90 min
- [ ] `0` 05 [Optimizers](../06-deep-learning/05_optimizers.ipynb) · 90 min
- [ ] `0` 06 [Training dynamics](../06-deep-learning/06_training_dynamics.ipynb) · 90 min
- [ ] `0` 07 [Regularization and normalization](../06-deep-learning/07_regularization_and_normalization.ipynb) · 90 min
- [ ] `0` 08 [PyTorch tensors and autograd](../06-deep-learning/08_pytorch_tensors_and_autograd.ipynb) · 90 min
- [ ] `0` 09 [PyTorch training loop](../06-deep-learning/09_pytorch_training_loop.ipynb) · 90 min
- [ ] `0` 10 [Convolutions](../06-deep-learning/10_convolutions.ipynb) · 90 min
- [ ] `0` 11 [CNN architectures and transfer learning](../06-deep-learning/11_cnn_architectures_and_transfer_learning.ipynb) · 100 min
- [ ] `0` 12 [Recurrent neural networks](../06-deep-learning/12_recurrent_neural_networks.ipynb) · 90 min
- [ ] `0` 13 [LSTM and GRU](../06-deep-learning/13_lstm_and_gru.ipynb) · 100 min
- [ ] `0` 14 [Attention mechanism](../06-deep-learning/14_attention_mechanism.ipynb) · 90 min
- [ ] `0` 15 [Transformers from scratch](../06-deep-learning/15_transformers_from_scratch.ipynb) · 100 min
- [ ] `0` 16 [Embeddings and representation learning](../06-deep-learning/16_embeddings_and_representation_learning.ipynb) · 90 min
- [ ] `0` 17 [Autoencoders and VAEs](../06-deep-learning/17_autoencoders_and_vaes.ipynb) · 90 min
- [ ] `0` 18 [GANs](../06-deep-learning/18_gans.ipynb) · Stretch · 60 min
- [ ] `0` 19 [Practical deep learning](../06-deep-learning/19_practical_deep_learning.ipynb) · 90 min

- [ ] `0` [Interview bank](../06-deep-learning/interview.md): all questions answered aloud

### 07 · Generative AI

**01-llm-foundations** · 9 h

- [ ] `0` 01 [What is generative AI](../07-gen-ai/01-llm-foundations/01_what_is_generative_ai.ipynb) · 80 min
- [ ] `0` 02 [Tokenization](../07-gen-ai/01-llm-foundations/02_tokenization.ipynb) · 90 min
- [ ] `0` 03 [Embeddings and vector spaces](../07-gen-ai/01-llm-foundations/03_embeddings_and_vector_spaces.ipynb) · 90 min
- [ ] `0` 04 [Language modeling objective](../07-gen-ai/01-llm-foundations/04_language_modeling_objective.ipynb) · 90 min
- [ ] `0` 05 [Decoding and sampling](../07-gen-ai/01-llm-foundations/05_decoding_and_sampling.ipynb) · 90 min
- [ ] `0` 06 [Scaling laws and emergence](../07-gen-ai/01-llm-foundations/06_scaling_laws_and_emergence.ipynb) · 90 min

**02-architectures** · 12 h

- [ ] `0` 01 [Modern decoder transformer](../07-gen-ai/02-architectures/01_modern_decoder_transformer.ipynb) · 100 min
- [ ] `0` 02 [BERT and encoder models](../07-gen-ai/02-architectures/02_bert_and_encoder_models.ipynb) · 100 min
- [ ] `0` 03 [GPT family and decoder only models](../07-gen-ai/02-architectures/03_gpt_family_and_decoder_only_models.ipynb) · 90 min
- [ ] `0` 04 [Encoder decoder models](../07-gen-ai/02-architectures/04_encoder_decoder_models.ipynb) · 90 min
- [ ] `0` 05 [Positional encodings and long context](../07-gen-ai/02-architectures/05_positional_encodings_and_long_context.ipynb) · 90 min
- [ ] `0` 06 [Attention variants and efficiency](../07-gen-ai/02-architectures/06_attention_variants_and_efficiency.ipynb) · 100 min
- [ ] `0` 07 [Mixture of experts](../07-gen-ai/02-architectures/07_mixture_of_experts.ipynb) · 90 min
- [ ] `0` 08 [State space models and hybrids](../07-gen-ai/02-architectures/08_state_space_models_and_hybrids.ipynb) · Stretch · 75 min

**03-training-and-alignment** · 11 h

- [ ] `0` 01 [Pretraining at scale](../07-gen-ai/03-training-and-alignment/01_pretraining_at_scale.ipynb) · 100 min
- [ ] `0` 02 [Supervised fine tuning](../07-gen-ai/03-training-and-alignment/02_supervised_fine_tuning.ipynb) · 90 min
- [ ] `0` 03 [PEFT LoRA QLoRA](../07-gen-ai/03-training-and-alignment/03_peft_lora_qlora.ipynb) · 95 min
- [ ] `0` 04 [RLHF](../07-gen-ai/03-training-and-alignment/04_rlhf.ipynb) · 100 min
- [ ] `0` 05 [Preference optimization](../07-gen-ai/03-training-and-alignment/05_preference_optimization.ipynb) · 100 min
- [ ] `0` 06 [RL for reasoning](../07-gen-ai/03-training-and-alignment/06_rl_for_reasoning.ipynb) · 100 min
- [ ] `0` 07 [Distillation and compression](../07-gen-ai/03-training-and-alignment/07_distillation_and_compression.ipynb) · Stretch · 80 min

**04-inference-and-serving** · 8 h

- [ ] `0` 01 [Inference fundamentals](../07-gen-ai/04-inference-and-serving/01_inference_fundamentals.ipynb) · 90 min
- [ ] `0` 02 [Quantization](../07-gen-ai/04-inference-and-serving/02_quantization.ipynb) · 110 min
- [ ] `0` 03 [Serving systems](../07-gen-ai/04-inference-and-serving/03_serving_systems.ipynb) · 100 min
- [ ] `0` 04 [Speculative decoding](../07-gen-ai/04-inference-and-serving/04_speculative_decoding.ipynb) · 100 min
- [ ] `0` 05 [Cost and latency engineering](../07-gen-ai/04-inference-and-serving/05_cost_and_latency_engineering.ipynb) · 100 min

**05-prompting-and-evaluation** · 5 h

- [ ] `0` 01 [Prompt engineering](../07-gen-ai/05-prompting-and-evaluation/01_prompt_engineering.ipynb) · 90 min
- [ ] `0` 02 [Evaluating LLMs](../07-gen-ai/05-prompting-and-evaluation/02_evaluating_llms.ipynb) · 100 min
- [ ] `0` 03 [Hallucinations safety and guardrails](../07-gen-ai/05-prompting-and-evaluation/03_hallucinations_safety_and_guardrails.ipynb) · 100 min

**06-rag** · 14 h

- [ ] `0` 01 [Why RAG](../07-gen-ai/06-rag/01_why_rag.ipynb) · 90 min
- [ ] `0` 02 [Chunking and embeddings](../07-gen-ai/06-rag/02_chunking_and_embeddings.ipynb) · 110 min
- [ ] `0` 03 [Vector search and ANN](../07-gen-ai/06-rag/03_vector_search_and_ann.ipynb) · 120 min
- [ ] `0` 04 [Sparse retrieval BM25](../07-gen-ai/06-rag/04_sparse_retrieval_bm25.ipynb) · 110 min
- [ ] `0` 05 [Hybrid search and fusion](../07-gen-ai/06-rag/05_hybrid_search_and_fusion.ipynb) · 100 min
- [ ] `0` 06 [Reranking and generation](../07-gen-ai/06-rag/06_reranking_and_generation.ipynb) · 110 min
- [ ] `0` 07 [RAG evaluation and failure modes](../07-gen-ai/06-rag/07_rag_evaluation_and_failure_modes.ipynb) · 110 min
- [ ] `0` 08 [Advanced RAG](../07-gen-ai/06-rag/08_advanced_rag.ipynb) · 120 min

**07-agents** · 11 h

- [ ] `0` 01 [What are agents](../07-gen-ai/07-agents/01_what_are_agents.ipynb) · 90 min
- [ ] `0` 02 [Tool use and function calling](../07-gen-ai/07-agents/02_tool_use_and_function_calling.ipynb) · 90 min
- [ ] `0` 03 [Memory planning and reflection](../07-gen-ai/07-agents/03_memory_planning_and_reflection.ipynb) · 90 min
- [ ] `0` 04 [LangChain building blocks](../07-gen-ai/07-agents/04_langchain_building_blocks.ipynb) · Stretch · 60 min
- [ ] `0` 05 [LangGraph orchestration](../07-gen-ai/07-agents/05_langgraph_orchestration.ipynb) · Stretch · 75 min
- [ ] `0` 06 [Multi agent systems](../07-gen-ai/07-agents/06_multi_agent_systems.ipynb) · 90 min
- [ ] `0` 07 [Protocols MCP and A2A](../07-gen-ai/07-agents/07_protocols_mcp_and_a2a.ipynb) · 90 min
- [ ] `0` 08 [Agent evaluation and safety](../07-gen-ai/07-agents/08_agent_evaluation_and_safety.ipynb) · 100 min

**08-image-generation** · 10 h

- [ ] `0` 01 [Generative model families](../07-gen-ai/08-image-generation/01_generative_model_families.ipynb) · 100 min
- [ ] `0` 02 [Diffusion from scratch](../07-gen-ai/08-image-generation/02_diffusion_from_scratch.ipynb) · 110 min
- [ ] `0` 03 [Latent diffusion and stable diffusion](../07-gen-ai/08-image-generation/03_latent_diffusion_and_stable_diffusion.ipynb) · 110 min
- [ ] `0` 04 [Diffusion transformers and flow matching](../07-gen-ai/08-image-generation/04_diffusion_transformers_and_flow_matching.ipynb) · 110 min
- [ ] `0` 05 [Autoregressive and unified image generation](../07-gen-ai/08-image-generation/05_autoregressive_and_unified_image_generation.ipynb) · 110 min
- [ ] `0` 06 [Control editing and video](../07-gen-ai/08-image-generation/06_control_editing_and_video.ipynb) · Stretch · 80 min

**09-multimodal-and-world-models** · 6 h

- [ ] `0` 01 [Vision transformers and CLIP](../07-gen-ai/09-multimodal-and-world-models/01_vision_transformers_and_clip.ipynb) · 100 min
- [ ] `0` 02 [Vision language models](../07-gen-ai/09-multimodal-and-world-models/02_vision_language_models.ipynb) · 100 min
- [ ] `0` 03 [JEPA and world models](../07-gen-ai/09-multimodal-and-world-models/03_jepa_and_world_models.ipynb) · 100 min
- [ ] `0` 04 [Speech and audio](../07-gen-ai/09-multimodal-and-world-models/04_speech_and_audio.ipynb) · Stretch · 75 min

**10-frontier** · 0 h

- [ ] `0` — [DeepSeek](../07-gen-ai/10-frontier/deepseek.md)
- [ ] `0` — [Latent and concept level models](../07-gen-ai/10-frontier/latent_and_concept_level_models.md)
- [ ] `0` — [Reasoning and test time compute](../07-gen-ai/10-frontier/reasoning_and_test_time_compute.md)
- [ ] `0` — [Efficient architectures](../07-gen-ai/10-frontier/efficient_architectures.md)
- [ ] `0` — [World models and JEPA](../07-gen-ai/10-frontier/world_models_and_jepa.md)
- [ ] `0` — [Image and video generation](../07-gen-ai/10-frontier/image_and_video_generation.md)
- [ ] `0` — [Training and optimizers](../07-gen-ai/10-frontier/training_and_optimizers.md)
- [ ] `0` — [Agents and tooling](../07-gen-ai/10-frontier/agents_and_tooling.md)
- [ ] `0` — [Open models timeline](../07-gen-ai/10-frontier/open_models_timeline.md)

- [ ] `0` [Interview bank](../07-gen-ai/interview.md): all questions answered aloud

### 08 · Data structures and algorithms

- [ ] `0` 00 [How to practice](../08-dsa/00_how_to_practice.md) · 60 min
- [ ] `0` 01 [Complexity analysis](../08-dsa/01_complexity_analysis.ipynb) · 90 min
- [ ] `0` 02 [Arrays and prefix sums](../08-dsa/02_arrays_and_prefix_sums.ipynb) · 100 min
- [ ] `0` 03 [Hashing](../08-dsa/03_hashing.ipynb) · 100 min
- [ ] `0` 04 [Two pointers](../08-dsa/04_two_pointers.ipynb) · 100 min
- [ ] `0` 05 [Sliding window](../08-dsa/05_sliding_window.ipynb) · 90 min
- [ ] `0` 06 [Binary search](../08-dsa/06_binary_search.ipynb) · 90 min
- [ ] `0` 07 [Sorting algorithms](../08-dsa/07_sorting_algorithms.ipynb) · 100 min
- [ ] `0` 08 [Linked lists](../08-dsa/08_linked_lists.ipynb) · 95 min
- [ ] `0` 09 [Stacks queues and monotonic structures](../08-dsa/09_stacks_queues_and_monotonic_structures.ipynb) · 95 min
- [ ] `0` 10 [Recursion and backtracking](../08-dsa/10_recursion_and_backtracking.ipynb) · 100 min
- [ ] `0` 11 [Trees and traversals](../08-dsa/11_trees_and_traversals.ipynb) · 100 min
- [ ] `0` 12 [Binary search trees](../08-dsa/12_binary_search_trees.ipynb) · 95 min
- [ ] `0` 13 [Heaps and priority queues](../08-dsa/13_heaps_and_priority_queues.ipynb) · 100 min
- [ ] `0` 14 [Graphs fundamentals](../08-dsa/14_graphs_fundamentals.ipynb) · 100 min
- [ ] `0` 15 [Topological sort and union find](../08-dsa/15_topological_sort_and_union_find.ipynb) · 100 min
- [ ] `0` 16 [Shortest paths and MST](../08-dsa/16_shortest_paths_and_mst.ipynb) · 110 min
- [ ] `0` 17 [Tries](../08-dsa/17_tries.ipynb) · 95 min
- [ ] `0` 18 [Intervals and sweep line](../08-dsa/18_intervals_and_sweep_line.ipynb) · 95 min
- [ ] `0` 19 [Greedy algorithms](../08-dsa/19_greedy_algorithms.ipynb) · 95 min
- [ ] `0` 20 [Dynamic programming fundamentals](../08-dsa/20_dynamic_programming_fundamentals.ipynb) · 110 min
- [ ] `0` 21 [Dynamic programming patterns](../08-dsa/21_dynamic_programming_patterns.ipynb) · 150 min
- [ ] `0` 22 [Bit manipulation and math](../08-dsa/22_bit_manipulation_and_math.ipynb) · 95 min
- [ ] `0` 23 [Advanced data structures](../08-dsa/23_advanced_data_structures.ipynb) · Stretch · 70 min
- [ ] `0` 24 [String algorithms](../08-dsa/24_string_algorithms.ipynb) · Stretch · 70 min

- [ ] `0` [Interview bank](../08-dsa/interview.md): all questions answered aloud

### 09 · Rust — from scratch, for Python developers

**01-basics** · 15 h

- [ ] `0` 01 [Why Rust and setup](../09-rust/01-basics/01_why_rust_and_setup.md) · 75 min
- [ ] `0` 02 [Variables types and mutability](../09-rust/01-basics/02_variables_types_and_mutability.md) · 75 min
- [ ] `0` 03 [Compound types and strings intro](../09-rust/01-basics/03_compound_types_and_strings_intro.md) · 75 min
- [ ] `0` 04 [Functions and expressions](../09-rust/01-basics/04_functions_and_expressions.md) · 75 min
- [ ] `0` 05 [Control flow](../09-rust/01-basics/05_control_flow.md) · 75 min
- [ ] `0` 06 [Ownership](../09-rust/01-basics/06_ownership.md) · 75 min
- [ ] `0` 07 [References and borrowing](../09-rust/01-basics/07_references_and_borrowing.md) · 75 min
- [ ] `0` 08 [Structs and methods](../09-rust/01-basics/08_structs_and_methods.md) · 75 min
- [ ] `0` 09 [Enums and pattern matching](../09-rust/01-basics/09_enums_and_pattern_matching.md) · 75 min
- [ ] `0` 10 [Collections](../09-rust/01-basics/10_collections.md) · 75 min
- [ ] `0` 11 [Error handling](../09-rust/01-basics/11_error_handling.md) · 75 min
- [ ] `0` 12 [Modules crates and cargo](../09-rust/01-basics/12_modules_crates_and_cargo.md) · 75 min

**02-intermediate** · 11 h

- [ ] `0` 01 [Generics](../09-rust/02-intermediate/01_generics.md) · 75 min
- [ ] `0` 02 [Traits](../09-rust/02-intermediate/02_traits.md) · 75 min
- [ ] `0` 03 [Lifetimes](../09-rust/02-intermediate/03_lifetimes.md) · 75 min
- [ ] `0` 04 [Closures](../09-rust/02-intermediate/04_closures.md) · 75 min
- [ ] `0` 05 [Iterators](../09-rust/02-intermediate/05_iterators.md) · 75 min
- [ ] `0` 06 [Smart pointers and interior mutability](../09-rust/02-intermediate/06_smart_pointers_and_interior_mutability.md) · 75 min
- [ ] `0` 07 [Testing docs and tooling](../09-rust/02-intermediate/07_testing_docs_and_tooling.md) · 75 min
- [ ] `0` 08 [Strings text and formatting deep dive](../09-rust/02-intermediate/08_strings_text_and_formatting_deep_dive.md) · 75 min
- [ ] `0` 09 [Idiomatic Rust and patterns](../09-rust/02-intermediate/09_idiomatic_rust_and_patterns.md) · 75 min

**03-advanced** · 10 h

- [ ] `0` 01 [Concurrency threads and channels](../09-rust/03-advanced/01_concurrency_threads_and_channels.md) · 75 min
- [ ] `0` 02 [Async Rust and Tokio](../09-rust/03-advanced/02_async_rust_and_tokio.md) · 75 min
- [ ] `0` 03 [Advanced traits](../09-rust/03-advanced/03_advanced_traits.md) · 75 min
- [ ] `0` 04 [Dispatch and memory layout](../09-rust/03-advanced/04_dispatch_and_memory_layout.md) · 75 min
- [ ] `0` 05 [Macros](../09-rust/03-advanced/05_macros.md) · Stretch · 45 min
- [ ] `0` 06 [Unsafe Rust and FFI](../09-rust/03-advanced/06_unsafe_rust_and_ffi.md) · Stretch · 45 min
- [ ] `0` 07 [Performance and profiling](../09-rust/03-advanced/07_performance_and_profiling.md) · 75 min
- [ ] `0` 08 [Rust and Python interop](../09-rust/03-advanced/08_rust_and_python_interop.md) + [lab](../09-rust/03-advanced/08_rust_and_python_interop_lab.ipynb) · 120 min
- [ ] `0` 09 [Rust for data and ML](../09-rust/03-advanced/09_rust_for_data_and_ml.md) · Stretch · 40 min

**04-projects** · 7 h

- [ ] `0` 01 [CLI tool](../09-rust/04-projects/01_cli_tool.md) · 120 min
- [ ] `0` 02 [Key value store](../09-rust/04-projects/02_key_value_store.md) · 150 min
- [ ] `0` 03 [Concurrent server or scraper](../09-rust/04-projects/03_concurrent_server_or_scraper.md) · Stretch · 150 min

**05-data-structures** · 17 h

- [ ] `0` 01 [Complexity and DSA in Rust](../09-rust/05-data-structures/01_complexity_and_dsa_in_rust.md) · 75 min
- [ ] `0` 02 [Vec and slices internals](../09-rust/05-data-structures/02_vec_and_slices_internals.md) · 75 min
- [ ] `0` 03 [Binary search and sorted vecs](../09-rust/05-data-structures/03_binary_search_and_sorted_vecs.md) · 75 min
- [ ] `0` 04 [Strings and bytes for DSA](../09-rust/05-data-structures/04_strings_and_bytes_for_dsa.md) · 75 min
- [ ] `0` 05 [HashMap and HashSet internals](../09-rust/05-data-structures/05_hashmap_and_hashset_internals.md) · 75 min
- [ ] `0` 06 [BTreeMap and BTreeSet sorted containers](../09-rust/05-data-structures/06_btreemap_and_btreeset_sorted_containers.md) · 75 min
- [ ] `0` 07 [Stacks queues and deques](../09-rust/05-data-structures/07_stacks_queues_and_deques.md) · 75 min
- [ ] `0` 08 [Heaps and priority queues](../09-rust/05-data-structures/08_heaps_and_priority_queues.md) · 75 min
- [ ] `0` 09 [Linked lists in Rust](../09-rust/05-data-structures/09_linked_lists_in_rust.md) · 90 min
- [ ] `0` 10 [Trees in Rust](../09-rust/05-data-structures/10_trees_in_rust.md) · 90 min
- [ ] `0` 11 [Graphs union-find and arenas](../09-rust/05-data-structures/11_graphs_union_find_and_arenas.md) · 90 min
- [ ] `0` 12 [Advanced structures for DSA](../09-rust/05-data-structures/12_advanced_structures_for_dsa.md) · Stretch · 75 min
- [ ] `0` 13 [Choosing the right structure](../09-rust/05-data-structures/13_choosing_the_right_structure.md) · 90 min

- [ ] `0` [Interview bank](../09-rust/interview.md): all questions answered aloud

### 10 · System design

**01-fundamentals** · 31 h

- [ ] `0` 00 [How to approach system design](../10-system-design/01-fundamentals/00_how_to_approach_system_design.md) · 75 min
- [ ] `0` 01 [Estimation and latency numbers](../10-system-design/01-fundamentals/01_estimation_and_latency_numbers.md) + [lab](../10-system-design/01-fundamentals/01_estimation_and_latency_numbers_lab.ipynb) · 135 min
- [ ] `0` 02 [Scalability, availability and reliability](../10-system-design/01-fundamentals/02_scalability_availability_reliability.md) · 90 min
- [ ] `0` 03 [Load balancing and proxies](../10-system-design/01-fundamentals/03_load_balancing_and_proxies.md) · 90 min
- [ ] `0` 04 [Caching](../10-system-design/01-fundamentals/04_caching.md) + [lab](../10-system-design/01-fundamentals/04_caching_lab.ipynb) · 120 min
- [ ] `0` 05 [CDN and edge](../10-system-design/01-fundamentals/05_cdn_and_edge.md) · 75 min
- [ ] `0` 06 [Databases in system design](../10-system-design/01-fundamentals/06_databases_in_system_design.md) · 80 min
- [ ] `0` 07 [Replication, partitioning and consistent hashing](../10-system-design/01-fundamentals/07_replication_partitioning_consistent_hashing.md) + [lab](../10-system-design/01-fundamentals/07_replication_partitioning_consistent_hashing_lab.ipynb) · 135 min
- [ ] `0` 08 [Consistency, CAP and consensus](../10-system-design/01-fundamentals/08_consistency_cap_and_consensus.md) · 95 min
- [ ] `0` 09 [Message queues and streaming](../10-system-design/01-fundamentals/09_message_queues_and_streaming.md) · 90 min
- [ ] `0` 10 [API design](../10-system-design/01-fundamentals/10_api_design.md) · 90 min
- [ ] `0` 11 [Rate limiting](../10-system-design/01-fundamentals/11_rate_limiting.md) + [lab](../10-system-design/01-fundamentals/11_rate_limiting_lab.ipynb) · 125 min
- [ ] `0` 12 [Resilience patterns](../10-system-design/01-fundamentals/12_resilience_patterns.md) + [lab](../10-system-design/01-fundamentals/12_resilience_patterns_lab.ipynb) · 135 min
- [ ] `0` 13 [Observability](../10-system-design/01-fundamentals/13_observability.md) + [lab](../10-system-design/01-fundamentals/13_observability_lab.ipynb) · 130 min
- [ ] `0` 14 [Security fundamentals](../10-system-design/01-fundamentals/14_security_fundamentals.md) · 85 min
- [ ] `0` 15 [Storage and data platforms](../10-system-design/01-fundamentals/15_storage_and_data_platforms.md) · 85 min
- [ ] `0` 16 [Batch and stream processing](../10-system-design/01-fundamentals/16_batch_and_stream_processing.md) · Stretch · 85 min
- [ ] `0` 17 [Search systems](../10-system-design/01-fundamentals/17_search_systems.md) · Stretch · 75 min
- [ ] `0` 18 [Microservices and architecture patterns](../10-system-design/01-fundamentals/18_microservices_and_architecture_patterns.md) · 75 min

**02-case-studies** · 21 h

- [ ] `0` 01 [URL shortener](../10-system-design/02-case-studies/01_url_shortener.md) · 90 min
- [ ] `0` 02 [Rate limiter service](../10-system-design/02-case-studies/02_rate_limiter_service.md) · 90 min
- [ ] `0` 03 [Distributed key–value store and cache](../10-system-design/02-case-studies/03_distributed_key_value_store_and_cache.md) · 90 min
- [ ] `0` 04 [News feed](../10-system-design/02-case-studies/04_news_feed.md) · 90 min
- [ ] `0` 05 [Chat and messaging](../10-system-design/02-case-studies/05_chat_and_messaging.md) · 90 min
- [ ] `0` 06 [Notification system](../10-system-design/02-case-studies/06_notification_system.md) · 90 min
- [ ] `0` 07 [Video streaming platform](../10-system-design/02-case-studies/07_video_streaming_platform.md) · 100 min
- [ ] `0` 08 [Search autocomplete](../10-system-design/02-case-studies/08_search_autocomplete.md) · 90 min
- [ ] `0` 09 [Web crawler](../10-system-design/02-case-studies/09_web_crawler.md) · 95 min
- [ ] `0` 10 [Ride sharing and geospatial](../10-system-design/02-case-studies/10_ride_sharing_and_geospatial.md) · 95 min
- [ ] `0` 11 [Payment system](../10-system-design/02-case-studies/11_payment_system.md) · 90 min
- [ ] `0` 12 [Distributed job scheduler](../10-system-design/02-case-studies/12_distributed_job_scheduler.md) · Stretch · 90 min
- [ ] `0` 13 [ML system: recommendations](../10-system-design/02-case-studies/13_ml_system_recommendations.md) · 90 min
- [ ] `0` 14 [LLM application platform](../10-system-design/02-case-studies/14_llm_application_platform.md) · 90 min

- [ ] `0` [Interview bank](../10-system-design/interview.md): all questions answered aloud

### 12 · Cybersecurity

**01-foundations** · 7 h

- [ ] `0` 01 [Security mindset and threat landscape](../12-cybersecurity/01-foundations/01_security_mindset_and_threat_landscape.md) · 80 min
- [ ] `0` 02 [Threat modeling](../12-cybersecurity/01-foundations/02_threat_modeling.md) · 85 min
- [ ] `0` 03 [Personal security hygiene](../12-cybersecurity/01-foundations/03_personal_security_hygiene.ipynb) · 90 min
- [ ] `0` 04 [Linux security basics](../12-cybersecurity/01-foundations/04_linux_security_basics.ipynb) · 95 min
- [ ] `0` 05 [Network security basics](../12-cybersecurity/01-foundations/05_network_security_basics.md) · 85 min

**02-cryptography** · 7 h

- [ ] `0` 01 [Hashes MACs and randomness](../12-cybersecurity/02-cryptography/01_hashes_macs_and_randomness.ipynb) · 90 min
- [ ] `0` 02 [Symmetric encryption](../12-cybersecurity/02-cryptography/02_symmetric_encryption.ipynb) · 90 min
- [ ] `0` 03 [Public key crypto and PKI](../12-cybersecurity/02-cryptography/03_public_key_crypto_and_pki.ipynb) · 100 min
- [ ] `0` 04 [Password storage and cracking](../12-cybersecurity/02-cryptography/04_password_storage_and_cracking.ipynb) · 85 min
- [ ] `0` 05 [Crypto failures and post quantum](../12-cybersecurity/02-cryptography/05_crypto_failures_and_post_quantum.ipynb) · Stretch · 75 min

**03-web-application-security** · 9 h

- [ ] `0` 01 [Web security model](../12-cybersecurity/03-web-application-security/01_web_security_model.ipynb) · 90 min
- [ ] `0` 02 [Injection](../12-cybersecurity/03-web-application-security/02_injection.ipynb) · 90 min
- [ ] `0` 03 [XSS and CSRF](../12-cybersecurity/03-web-application-security/03_xss_and_csrf.ipynb) · 90 min
- [ ] `0` 04 [Authentication and sessions](../12-cybersecurity/03-web-application-security/04_authentication_and_sessions.ipynb) · 95 min
- [ ] `0` 05 [Access control SSRF and API security](../12-cybersecurity/03-web-application-security/05_access_control_ssrf_and_api_security.ipynb) · 90 min
- [ ] `0` 06 [Secure development and supply chain](../12-cybersecurity/03-web-application-security/06_secure_development_and_supply_chain.md) · 85 min

**04-systems-and-network-security** · 7 h

- [ ] `0` 01 [Memory safety and exploit mitigations](../12-cybersecurity/04-systems-and-network-security/01_memory_safety_and_exploit_mitigations.md) · 85 min
- [ ] `0` 02 [Privilege escalation and hardening](../12-cybersecurity/04-systems-and-network-security/02_privilege_escalation_and_hardening.ipynb) · 95 min
- [ ] `0` 03 [Network attacks and defenses](../12-cybersecurity/04-systems-and-network-security/03_network_attacks_and_defenses.ipynb) · 100 min
- [ ] `0` 04 [Malware and ransomware](../12-cybersecurity/04-systems-and-network-security/04_malware_and_ransomware.md) · 85 min
- [ ] `0` 05 [Cloud and container security](../12-cybersecurity/04-systems-and-network-security/05_cloud_and_container_security.md) · Stretch · 75 min

**05-defensive-operations** · 7 h

- [ ] `0` 01 [Logging and monitoring](../12-cybersecurity/05-defensive-operations/01_logging_and_monitoring.ipynb) · 90 min
- [ ] `0` 02 [Detection engineering](../12-cybersecurity/05-defensive-operations/02_detection_engineering.ipynb) · 90 min
- [ ] `0` 03 [Incident response and forensics basics](../12-cybersecurity/05-defensive-operations/03_incident_response_and_forensics_basics.ipynb) · 90 min
- [ ] `0` 04 [Vulnerability management](../12-cybersecurity/05-defensive-operations/04_vulnerability_management.ipynb) · 90 min
- [ ] `0` 05 [Frameworks and governance](../12-cybersecurity/05-defensive-operations/05_frameworks_and_governance.md) · Stretch · 55 min

**06-offensive-security-and-ctf** · 9 h

- [ ] `0` 01 [Ethics law and rules of engagement](../12-cybersecurity/06-offensive-security-and-ctf/01_ethics_law_and_rules_of_engagement.md) · 75 min
- [ ] `0` 02 [Reconnaissance and enumeration](../12-cybersecurity/06-offensive-security-and-ctf/02_reconnaissance_and_enumeration.ipynb) · 90 min
- [ ] `0` 03 [Web exploitation walkthrough](../12-cybersecurity/06-offensive-security-and-ctf/03_web_exploitation_walkthrough.ipynb) · 120 min
- [ ] `0` 04 [Forensics and steganography for CTF](../12-cybersecurity/06-offensive-security-and-ctf/04_forensics_and_steganography_for_ctf.ipynb) · 100 min
- [ ] `0` 05 [Reverse engineering and binary exploitation intro](../12-cybersecurity/06-offensive-security-and-ctf/05_reverse_engineering_and_binary_exploitation_intro.md) · Stretch · 90 min
- [ ] `0` 06 [CTF playbook](../12-cybersecurity/06-offensive-security-and-ctf/06_ctf_playbook.md) · 75 min

**07-ai-security** · 3 h

- [ ] `0` 01 [LLM application security](../12-cybersecurity/07-ai-security/01_llm_application_security.ipynb) · 100 min
- [ ] `0` 02 [Attacks on ML models](../12-cybersecurity/07-ai-security/02_attacks_on_ml_models.ipynb) · 100 min

- [ ] `0` [Interview bank](../12-cybersecurity/interview.md): all questions answered aloud

### 13 · Go — from scratch, for people who know some Python and Rust

**01-basics** · 11 h

- [ ] `0` 01 [Why Go and setup](../13-go/01-basics/01_why_go_and_setup.md) · 60 min
- [ ] `0` 02 [Variables, types and zero values](../13-go/01-basics/02_variables_types_and_zero_values.md) · 60 min
- [ ] `0` 03 [Control flow and functions](../13-go/01-basics/03_control_flow_and_functions.md) · 70 min
- [ ] `0` 04 [Arrays, slices and maps](../13-go/01-basics/04_arrays_slices_and_maps.md) · 75 min
- [ ] `0` 05 [Strings, runes and bytes](../13-go/01-basics/05_strings_runes_and_bytes.md) · 70 min
- [ ] `0` 06 [Structs, methods and pointers](../13-go/01-basics/06_structs_methods_and_pointers.md) · 75 min
- [ ] `0` 07 [Interfaces](../13-go/01-basics/07_interfaces.md) · 75 min
- [ ] `0` 08 [Errors, defer and panic](../13-go/01-basics/08_errors_defer_and_panic.md) · 80 min
- [ ] `0` 09 [Packages, modules and tooling](../13-go/01-basics/09_packages_modules_and_tooling.md) · 75 min

**02-intermediate** · 12 h

- [ ] `0` 01 [Generics](../13-go/02-intermediate/01_generics.md) · 75 min
- [ ] `0` 02 [Closures and iterators](../13-go/02-intermediate/02_closures_and_iterators.md) · 75 min
- [ ] `0` 03 [Goroutines and channels](../13-go/02-intermediate/03_goroutines_and_channels.md) · 75 min
- [ ] `0` 04 [Select, context and concurrency patterns](../13-go/02-intermediate/04_select_context_and_concurrency_patterns.md) · 80 min
- [ ] `0` 05 [Sync and the memory model](../13-go/02-intermediate/05_sync_and_the_memory_model.md) · 80 min
- [ ] `0` 06 [Testing, benchmarks and fuzzing](../13-go/02-intermediate/06_testing_benchmarks_and_fuzzing.md) · 85 min
- [ ] `0` 07 [I/O, files, JSON and time](../13-go/02-intermediate/07_io_files_json_and_time.md) · 85 min
- [ ] `0` 08 [HTTP services](../13-go/02-intermediate/08_http_services.md) · 90 min
- [ ] `0` 09 [Idiomatic Go and project layout](../13-go/02-intermediate/09_idiomatic_go_and_project_layout.md) · 80 min

**03-advanced** · 11 h

- [ ] `0` 01 [Scheduler and garbage collector](../13-go/03-advanced/01_scheduler_and_garbage_collector.md) · 80 min
- [ ] `0` 02 [Memory layout and performance](../13-go/03-advanced/02_memory_layout_and_performance.md) · 85 min
- [ ] `0` 03 [Advanced concurrency](../13-go/03-advanced/03_advanced_concurrency.md) · 80 min
- [ ] `0` 04 [Databases and SQL](../13-go/03-advanced/04_databases_and_sql.md) · 80 min
- [ ] `0` 05 [Services in production](../13-go/03-advanced/05_services_in_production.md) · 90 min
- [ ] `0` 06 [Reflection, code generation and cgo](../13-go/03-advanced/06_reflection_code_generation_and_cgo.md) · Stretch · 60 min
- [ ] `0` 07 [Go and Python](../13-go/03-advanced/07_go_and_python.md) + [lab](../13-go/03-advanced/07_go_and_python_lab.ipynb) · 120 min
- [ ] `0` 08 [Go for data and AI](../13-go/03-advanced/08_go_for_data_and_ai.md) · Stretch · 60 min

**04-projects** · 7 h

- [ ] `0` 01 [CLI tool](../13-go/04-projects/01_cli_tool.md) · 120 min
- [ ] `0` 02 [Key value store](../13-go/04-projects/02_key_value_store.md) · 150 min
- [ ] `0` 03 [Model gateway](../13-go/04-projects/03_model_gateway.md) · Stretch · 150 min

**05-data-structures** · 15 h

- [ ] `0` 01 [Complexity and DSA in Go](../13-go/05-data-structures/01_complexity_and_dsa_in_go.md) · 75 min
- [ ] `0` 02 [Slices and sorting for DSA](../13-go/05-data-structures/02_slices_and_sorting_for_dsa.md) · 80 min
- [ ] `0` 03 [Binary search and sorted data](../13-go/05-data-structures/03_binary_search_and_sorted_data.md) · 75 min
- [ ] `0` 04 [Strings and bytes for DSA](../13-go/05-data-structures/04_strings_and_bytes_for_dsa.md) · 75 min
- [ ] `0` 05 [Maps and sets](../13-go/05-data-structures/05_maps_and_sets.md) · 75 min
- [ ] `0` 06 [Stacks, queues and deques](../13-go/05-data-structures/06_stacks_queues_and_deques.md) · 80 min
- [ ] `0` 07 [Heaps and priority queues](../13-go/05-data-structures/07_heaps_and_priority_queues.md) · 75 min
- [ ] `0` 08 [Linked lists and LRU cache](../13-go/05-data-structures/08_linked_lists_and_lru_cache.md) · 75 min
- [ ] `0` 09 [Trees and tries](../13-go/05-data-structures/09_trees_and_tries.md) · 75 min
- [ ] `0` 10 [Graphs and union-find](../13-go/05-data-structures/10_graphs_and_union_find.md) · 80 min
- [ ] `0` 11 [Advanced structures](../13-go/05-data-structures/11_advanced_structures.md) · Stretch · 50 min
- [ ] `0` 12 [Choosing the right structure](../13-go/05-data-structures/12_choosing_the_right_structure.md) · 90 min

- [ ] `0` [Interview bank](../13-go/interview.md): all questions answered aloud

## Common mistakes

- **Ticking after reading.** Reading creates the feeling of knowing. Only a solved exercise or a spoken explanation shows it.
- **Tracking more than learning.** If the tracker costs more than five minutes a day, leave something out. The numbers and the mistakes log are enough.
- **Working from top to bottom.** The list is a map, not an order for everybody. Follow your study path.
- **Only adding new things.** Without repetition, the first weeks are gone when the interview comes. Plan at least one hour of repetition for four hours of new material.
- **Hiding from a `1`.** It isn't a bad grade. It is the most useful line on this page.

## Interview corner

**Q1. "How do you keep your knowledge up to date?" What can you answer with this page?**

<details><summary>Answer</summary>

Describe the routine and one real example: "I keep a list with a number per topic, and I review it every week. Last month I noticed that I could no longer explain the difference between a confidence interval and a credible interval, so I repeated it and used both on a small data set." A concrete gap that you closed is more convincing than a list of newsletters.
</details>

**Q2. "Which topic are you weakest in?"**

<details><summary>Answer</summary>

Name a real one that isn't the core of the job, say what you know already, and what you are doing about it, with a date. Your overview table gives you the honest answer. "I have no weaknesses" ends the conversation, and a disguised strength ("I work too much") has been heard too often.
</details>

## Exercises

### Exercise 1 — set it up (easy)

Make the private copy. Fill in the numbers for one track that you already know a little. For three lessons with a `2`, close the page and explain the topic aloud for two minutes. How many are still a `2`?

<details><summary>Solution</summary>

There is no right number. For most people at least one of the three falls back to `1`. That is the difference between recognising and producing, and it is the reason for this page. Write the topic into the review of this week.
</details>

### Exercise 2 — find your next ten hours (medium)

Choose a study path and a goal ("first interview in eight weeks"). Pick lessons for the next ten hours: first the `1`s that your path needs, then new Core lessons. Add up the minutes, and leave a quarter of the time free for repetition.

<details><summary>Solution</summary>

Example for the data-science path with ten hours: 2.5 hours stay free for repetition. The other 7.5 hours are 450 minutes, which is five to six lessons of 75 to 90 minutes. If your list has twelve lessons, it isn't a plan but a wish. Cut it now, not on Friday evening.
</details>

### Exercise 3 — make the log work (medium)

Take the last three problems or exercises that you got wrong, and write them into the mistakes log. The column "What went wrong" must not contain the words "careless" or "didn't know". What do you write instead?

<details><summary>Solution</summary>

Something you can act on. Not "careless with the index", but "didn't test the empty list before submitting". Not "didn't know the window function", but "used `GROUP BY` although every row had to stay; next time I ask first: do the rows stay?". A good entry contains a question or a check that would have prevented the mistake.
</details>

## Recap

- Work in `PROGRESS.private.md`. Git ignores it.
- A number from 0 to 3 says more than a tick. Tick at `2`: "I can do it and explain it without looking".
- The mistakes log names causes and has dates for repetition.
- Twenty minutes a week decide what you do next.

## Go deeper

- [Root README](../README.md) — the study paths and the format of the lessons.
- [DSA problem tracker](../08-dsa/problems.md) — the list of LeetCode problems with its own *Done* column.
- [Cybersecurity practice roadmap](../12-cybersecurity/practice-roadmap.md) — a plan for twelve weeks of practice, if you take that path.

**Next:** [lesson 08 — CV and portfolio](08_resume_and_portfolio.md).
