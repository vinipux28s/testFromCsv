import sys
import random


"""
-f - from column
-t - to column
-A - amount
-I - input file
-O output file
"""

#parses sys.args and return a dictionary
def parse_args() -> dict :
    result = {
        "FROM": "WORD",
        "TO": "TRANSLATION",
        "AMOUNT": "10",
        "INPUT": "data.csv",
        "OUTPUT": "test.txt",
    }

    for i in range(1, len(sys.argv)):
        arg = sys.argv[i]
        if arg == "--help": return None
        if arg == "-f": result["FROM"] = sys.argv[i+1]
        if arg == "-t": result["TO"] = sys.argv[i+1]
        if arg == "-A": result["AMOUNT"] = sys.argv[i+1]
        if arg == "-I": result["INPUT"] = sys.argv[i+1]
        if arg == "-O": result["OUTPUT"] = sys.argv[i+1]

    return result


def main() -> None:
    #parse args
    try:
        params: dict = parse_args()

    except Exception as e:
        print(f"Couldn't parse sys args: {e}")

    #print instructions if parse_args returned None
    if params is None:
        print("""
            -f - from column
            -t - to column
            -A - amount
            -I - input file
            -O output file
            """)
        
    else:
    
        output_string = "---------TEST FROM CSV-------" + "\n"*5#string, which conatins value which should be written to output file
        test_string = "" # string with test( 1. value - )
        answers_string = "" #strings, which contains value which should be written to answers part

        try:
            with open(params["INPUT"], "r") as data:
                #fetch fields
                fields: list[str] = data.readline().split(",")
                fields[0] = fields[0].replace("\ufeff", "") # get rid of \ufeff
                fields[-1] = fields[-1].replace("\n", "") ## get rid of \n

                #try to find index of 'from' and 'to' fields
                try:
                    from_field_index:int = fields.index(params["FROM"])
                except:
                    print(f"ERROR: Couldn't find column with name '{params["FROM"]}'")
                try:
                    to_field_index:int = fields.index(params["TO"])
                except:
                    print(f"ERROR: Couldn't find column with name '{params["TO"]}'")


                #fetch all data without fields
                lines = [line.split(",") for line in data.readlines()[1:]]

                #shuffle them
                random.shuffle(lines)


                #fill in test_string and answer_string
                try:
                    amount = len(lines) if params["AMOUNT"] == "*" else int(params["AMOUNT"])
                    for i in range(amount):
                        test_string += f'{i+1}. {lines[i][from_field_index]} - \n'
                        answers_string += f'{i+1}. {lines[i][to_field_index]}\n'

                except Exception as e:
                    print(f"WARNING: Amount specified {amount} is bigger than amount of lines in file({len(lines)})")


            #add test and answers to it
            output_string+=test_string
            output_string += "\n"*20
            output_string += answers_string
            output_string += "\n"*5

            #add a footer
            output_string+="---------TEST FROM CSV-------\n"
            output_string+="created by viniwell28 on github\n"


            #write output to file
            with open(params["OUTPUT"], "w") as file:
                file.write(output_string)
            

            print(f"Test is successfully created and written in to {params["OUTPUT"]}")


        #print an error if file is not found
        except: print(f"ERROR: No file '{params["INPUT"]}' found.")
        


if __name__=="__main__":
    main()