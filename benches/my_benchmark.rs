use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use strualgo::tree;

pub fn heap_push(c: &mut Criterion) {
    let mut group = c.benchmark_group("heap:push");

    for elems_num in [64, 128, 256, 512, 1024] {
        group.bench_with_input(
            BenchmarkId::new("DHeap<2>", elems_num),
            &elems_num,
            |b, elems_num| {
                b.iter_batched(
                    || tree::DHeap::<i64, 2>::with_capacity(*elems_num),
                    |mut heap| {
                        for i in (0..*elems_num as i64).rev() {
                            heap.push(i);
                        }
                    },
                    criterion::BatchSize::SmallInput,
                );
            },
        );
        group.bench_with_input(
            BenchmarkId::new("DHeap<4>", elems_num),
            &elems_num,
            |b, elems_num| {
                b.iter_batched(
                    || tree::DHeap::<i64, 4>::with_capacity(*elems_num),
                    |mut heap| {
                        for i in (0..*elems_num as i64).rev() {
                            heap.push(i);
                        }
                    },
                    criterion::BatchSize::SmallInput,
                );
            },
        );
    }
}

criterion_group!(benches, heap_push);
criterion_main!(benches);
