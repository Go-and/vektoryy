fn main() {
    // 1. Создание вектора
    // Используем Vec::new() для создания пустого вектора
    let mut vec1: Vec<i32> = Vec::new();
    
    // Используем макрос vec! для создания вектора с начальными значениями
    let mut vec2 = vec![1, 2, 3, 4, 5];

    // 2. Добавление элементов
    vec1.push(10); // Добавляем элемент в конец
    vec1.push(20);
    vec2.push(6);

    // 3. Доступ к элементам
    // Через индексацию (паника при выходе за границы)
    let third = &vec2[2];
    println!("Третий элемент: {}", third);

    // Через метод get (возвращает Option)
    match vec2.get(2) {
        Some(third) => println!("Третий элемент: {}", third),
        None => println!("Третьего элемента нет"),
    }

    // 4. Итерация по вектору
    // Заимствование неизменяемых ссылок
    println!("Элементы vec2:");
    for i in &vec2 {
        println!("{}", i);
    }

    // Изменяемые ссылки для модификации элементов
    for i in &mut vec1 {
        *i += 5; // Разыменовываем и меняем значение
    }

    // 5. Удаление элементов
    vec2.pop(); // Удаляем последний элемент

    // 6. Вектор с разными типами через enum
    #[derive(Debug)]
    enum SpreadsheetCell {
        Int(i32),
        Float(f64),
        Text(String),
    }

    let row = vec![
        SpreadsheetCell::Int(3),
        SpreadsheetCell::Float(10.12),
        SpreadsheetCell::Text(String::from("blue")),
    ];

    // 7. Другие полезные методы
    println!("Длина vec1: {}", vec1.len());
    println!("Емкость vec2: {}", vec2.capacity());

    // Вставка в произвольную позицию
    vec2.insert(1, 100); // Вставляем 100 на позицию 1

    // Удаление по индексу
    vec2.remove(0); // Удаляем первый элемент

    // 8. Преобразование в слайс
    let slice: &[i32] = &vec2[1..3];
    println!("Срез: {:?}", slice);
}
