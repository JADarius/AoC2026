#include <stdio.h>
#if defined(SECOND_PART)
#include <limits.h>
#endif

int main()
{
	FILE *fin;
	fin = fopen("data.in", "rw");
	if (fin == NULL)
	{
		fprintf(stderr, "Error opening the file!\n");
		return -1;
	}
	int freq[1000] = {0};
	int curr_id;
	while(fscanf(fin, "%d\n", &curr_id) != EOF)
	{
		freq[curr_id]++;
	}
	fclose(fin);
#if defined(FIRST_PART)
	int top1 = 0, top2 = 0, top3 = 0;
#elif defined(SECOND_PART)
	int top1 = INT_MAX, top2 = INT_MAX, top3 = INT_MAX;
#else
#error "A part must be defined before compiling"
#endif
	int itop1 = 0, itop2 = 0, itop3 = 0;
	for (int i = 0; i < 1000; i++)
	{
#if defined(FIRST_PART)
		if (freq[i] > top1)
#elif defined(SECOND_PART)
		if (freq[i] == 0)
		{
			continue;
		}
		if (freq[i] < top1)
#endif
		{
			top3 = top2;
			itop3 = itop2;
			top2 = top1;
			itop2 = itop1;
			top1 = freq[i];
			itop1 = i;
			continue; 
		}
#if defined(FIRST_PART)
		if (freq[i] > top2)
#elif defined(SECOND_PART)
		if (freq[i] < top2)
#endif
		{
			top3 = top2;
			itop3 = itop2;
			top2 = freq[i];
			itop2 = i;
			continue;
		}
#if defined(FIRST_PART)
		if (freq[i] > top3)
#elif defined(SECOND_PART)
		if (freq[i] < top3)
#endif
		{
			top3 = freq[i];
			itop3 = i;
		}
	}
	printf("The IDs are %d, %d, %d. The product is %d\n", itop1, itop2, itop3, itop1 * itop2 * itop3);
	return 0;
}
