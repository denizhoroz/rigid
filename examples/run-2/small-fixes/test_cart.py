import unittest

from cart import total


class TotalTest(unittest.TestCase):
    def test_sums_items(self):
        self.assertEqual(total([{"name": "a", "price": 2.5, "quantity": 2}]), 5.0)

    def test_empty_cart_is_zero(self):
        self.assertEqual(total([]), 0)

    def test_bulk_discount_starts_at_10_items(self):
        self.assertEqual(total([{"name": "a", "price": 1.0, "quantity": 9}]), 9.0)
        self.assertEqual(total([{"name": "a", "price": 1.0, "quantity": 10}]), 9.0)

    def test_bulk_discount_counts_per_item(self):
        pens = {"name": "pen", "price": 1.0, "quantity": 5}
        books = {"name": "book", "price": 2.0, "quantity": 5}
        self.assertEqual(total([pens, books]), 15.0)
        self.assertEqual(total([pens, books, pens]), 19.0)


if __name__ == "__main__":
    unittest.main()
