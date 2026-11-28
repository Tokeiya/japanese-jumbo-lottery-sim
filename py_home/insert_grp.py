from pathlib import Path

from psycopg import Connection

from reader import gen_iterate


def insert_group(conn: Connection, path: Path, iteration_id: int):
    with conn.cursor() as cur:
        with cur.copy("""
                      COPY group_survey (unit_id, iteration_id, id, overlap, count) FROM STDIN;
                      """) as cpy:
            for idx, elem in enumerate(gen_iterate(path)):
                record = (iteration_id, *elem)

                if idx & 1023 == 0:
                    print(f"inserted {idx} rows")

                cpy.write_row(record)


def main():
    ...


if __name__ == "__main__":
    main()
