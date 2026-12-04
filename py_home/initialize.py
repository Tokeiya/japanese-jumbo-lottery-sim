from pathlib import Path

from psycopg import Connection, connect

from reader import gen_iterate


def insert_raw(conn: Connection, path: Path):
    with conn.cursor() as cur:
        with cur.copy("""
                      COPY raw_players (env_id, batch_id, player_id, strategy, prize, cnt, reward)
                          FROM STDIN;
                      """) as cpy:
            for idx, elem in enumerate(gen_iterate(path)):

                if idx & 16383 == 0:
                    print(f"inserted {idx} rows")

                cpy.write_row(elem)


def main():
    with connect(
            """postgresql://dell1:5432/lottery?options=-c%20synchronous_commit%3Doff%20-c%20session_replication_role%3Dreplica""") as conn:
        for file in Path("./data").glob("*players*.tsv"):
            insert_raw(conn, Path(file))


if __name__ == "__main__":
    main()
